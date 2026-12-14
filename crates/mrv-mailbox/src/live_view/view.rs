use std::collections::HashSet;

use jiff::tz::TimeZone;
use mrv_store::ReadPool;
use mrv_types::{ThreadId, ViewOptions, ViewSpec};

use super::ViewFilter;
use super::keys::{Expansion, KeyInputs, RowKey, compute_keys};
use crate::MailboxError;

// ANCHOR: live_view
/// One open message list in the core: what it shows, how it's ordered,
/// which threads are open, and the resulting row keys (decision 0018).
#[derive(Debug, Clone)]
pub struct LiveView {
    spec: ViewSpec,
    inputs: KeyInputs,
    keys: Vec<RowKey>,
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
    }

    /// Opens or closes one thread. Takes effect at the next rebuild.
    pub fn set_expanded(&mut self, thread: ThreadId, expanded: bool) {
        let expansion = &mut self.inputs.expansion;
        if expanded == expansion.all {
            expansion.toggled.remove(&thread);
        } else {
            expansion.toggled.insert(thread);
        }
    }

    /// Opens or closes every thread (`*` and `\` in Thunderbird).
    pub fn set_all_expanded(&mut self, expanded: bool) {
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
        self.keys = readers
            .read(move |conn| compute_keys(conn, &inputs))
            .await?;
        self.inputs.now = now;
        Ok(())
    }
    // ANCHOR_END: rebuild
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
