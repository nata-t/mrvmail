use std::collections::HashSet;

use jiff::tz::TimeZone;
use mrv_store::ReadPool;
use mrv_types::{ThreadId, ViewOptions, ViewSpec, ViewWindow};

use super::ViewFilter;
use super::keys::{Expansion, KeyInputs, RowKey, compute_keys};
use super::window::fetch_window;
use crate::MailboxError;

// ANCHOR: live_view
/// One open message list in the core: what it shows, how it's ordered,
/// which threads are open, and the resulting row keys (decision 0018).
#[derive(Debug, Clone)]
pub struct LiveView {
    spec: ViewSpec,
    pub(super) inputs: KeyInputs,
    pub(super) keys: Vec<RowKey>,
    /// Set while `keys` holds only the first rows (`fast_open.rs`): the view's
    /// real row count, until the full order replaces the prefix.
    pub(super) pending_total: Option<u32>,
    /// Bumped by every change, so a full order built from older inputs is
    /// never swapped in.
    pub(super) generation: u64,
    /// Where each message's row is; built on first use (`position.rs`).
    pub(super) positions: Option<super::position::Positions>,
}
// ANCHOR_END: live_view

impl LiveView {
    /// A view with no rows yet; call [`LiveView::rebuild`].
    ///
    /// # Errors
    ///
    /// [`MailboxError::InvalidView`] if the spec can't be shown.
    pub fn new(spec: ViewSpec, options: ViewOptions, tz: TimeZone) -> Result<Self, MailboxError> {
        let filter = ViewFilter::from_spec(&spec)?;
        let inputs = KeyInputs {
            filter,
            options,
            expansion: Expansion::default(),
            tz,
            now: 0,
        };
        Ok(Self {
            spec,
            inputs,
            keys: Vec::new(),
            pending_total: None,
            generation: 0,
            positions: None,
        })
    }

    #[must_use]
    pub fn spec(&self) -> &ViewSpec {
        &self.spec
    }

    #[must_use]
    pub fn options(&self) -> ViewOptions {
        self.inputs.options
    }

    #[must_use]
    pub fn filter(&self) -> &ViewFilter {
        &self.inputs.filter
    }

    #[must_use]
    pub fn keys(&self) -> &[RowKey] {
        &self.keys
    }

    #[must_use]
    pub fn is_expanded(&self, thread: ThreadId) -> bool {
        self.inputs.expansion.is_expanded(thread)
    }

    /// Changes sort or grouping. Takes effect at the next rebuild.
    pub fn set_options(&mut self, options: ViewOptions) {
        self.inputs.options = options;
        self.generation += 1;
    }

    /// Opens or closes one thread. Takes effect at the next rebuild.
    pub fn set_expanded(&mut self, thread: ThreadId, expanded: bool) {
        self.generation += 1;
        let expansion = &mut self.inputs.expansion;
        if expanded == expansion.all {
            expansion.toggled.remove(&thread);
        } else {
            expansion.toggled.insert(thread);
        }
    }

    /// Opens or closes every thread (`*` and `\` in Thunderbird).
    pub fn set_all_expanded(&mut self, expanded: bool) {
        self.generation += 1;
        self.inputs.expansion = Expansion {
            all: expanded,
            toggled: HashSet::new(),
        };
    }

    // ANCHOR: rebuild
    /// Reruns the key query on a read connection and replaces the row keys.
    /// `now` (Unix seconds) places messages into date groups.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the query fails.
    pub async fn rebuild(&mut self, readers: &ReadPool, now: i64) -> Result<(), MailboxError> {
        let inputs = KeyInputs {
            now,
            ..self.inputs.clone()
        };
        let keys = readers
            .read(move |conn| compute_keys(conn, &inputs))
            .await?;
        self.set_keys(keys);
        self.inputs.now = now;
        self.pending_total = None;
        self.generation += 1;
        Ok(())
    }
    // ANCHOR_END: rebuild

    /// The rows at `offset..offset + limit`, clamped to the view.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the rows can't be read.
    pub async fn window(
        &self,
        readers: &ReadPool,
        offset: u32,
        limit: u32,
    ) -> Result<ViewWindow, MailboxError> {
        let total = self.keys.len();
        let start = (offset as usize).min(total);
        let end = start.saturating_add(limit as usize).min(total);
        let keys = self.keys[start..end].to_vec();
        let expansion = self.inputs.expansion.clone();
        let rows = readers
            .read(move |conn| fetch_window(conn, &keys, &expansion))
            .await?;
        let total = self.count();
        Ok(ViewWindow {
            offset: u32::try_from(start).unwrap_or(u32::MAX),
            rows,
            total,
        })
    }

    /// How many rows the view has (messages, threads and headings).
    #[must_use]
    pub fn count(&self) -> u32 {
        self.pending_total
            .unwrap_or_else(|| u32::try_from(self.keys.len()).unwrap_or(u32::MAX))
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
