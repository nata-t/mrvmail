//! Opening a view fast (4.9.5a, B1 and B2). Ordering every row of a 200,000-
//! message folder takes about 100 ms; the list shows 30. So a date-sorted,
//! unthreaded view over folders answers from its first rows and an index-only
//! count, and builds the full order in the background.

use std::sync::Arc;

use mrv_store::StoreError;
use mrv_types::{FolderId, Grouping, MessageId, SortColumn, ViewHandle, ViewOptions, ViewSpec};
use rusqlite::{Connection, params_from_iter, types::Value};

use super::keys::compute_keys;
use super::{LiveView, LiveViews, RowKey};
use crate::{MailboxError, unix_now};

/// Rows a fast-opened view knows at first: the list's first two pages.
pub const PREFIX_ROWS: u32 = 200;
/// How long the full order waits before it's built. A view closed by then
/// (someone clicking through folders) costs nothing more; building every one
/// filled the read pool and slowed the next open.
const FINISH_DELAY: std::time::Duration = std::time::Duration::from_millis(150);

/// The folders of a view the fast path can open, if it can: unthreaded, by date.
fn fast_folders(spec: &ViewSpec, options: ViewOptions) -> Option<Vec<FolderId>> {
    if options.grouping != Grouping::Unthreaded || options.sort != SortColumn::Date {
        return None;
    }
    match spec {
        ViewSpec::Folder(folder) => Some(vec![*folder]),
        ViewSpec::Folders(folders) if !folders.is_empty() => Some(folders.clone()),
        _ => None,
    }
}

// ANCHOR: prefix_and_count
/// The first [`PREFIX_ROWS`] keys, walking the date index and stopping as
/// soon as enough messages in the folders turn up, and the view's row count
/// from the location index alone. Both take milliseconds on 200,000 rows.
fn prefix_and_count(
    conn: &Connection,
    folders: &[FolderId],
    descending: bool,
) -> Result<(Vec<RowKey>, u32), StoreError> {
    let marks = vec!["?"; folders.len()].join(", ");
    let ids = || folders.iter().map(|f| Value::from(f.0));
    let direction = if descending { "DESC" } else { "ASC" };
    let prefix = format!(
        "SELECT m.id FROM messages m INDEXED BY messages_date
         WHERE EXISTS (SELECT 1 FROM message_locations l
                       WHERE l.message_id = m.id AND l.folder_id IN ({marks}))
         ORDER BY m.date {direction}, m.id {direction} LIMIT {PREFIX_ROWS}"
    );
    let keys = conn
        .prepare(&prefix)?
        .query_map(params_from_iter(ids()), |r| {
            Ok(RowKey::Message(MessageId(r.get(0)?)))
        })?
        .collect::<Result<_, _>>()?;
    // A message in two of the folders is still one row.
    let count = format!(
        "SELECT count(DISTINCT message_id) FROM message_locations WHERE folder_id IN ({marks})"
    );
    let total = conn.query_row(&count, params_from_iter(ids()), |r| r.get(0))?;
    Ok((keys, total))
}
// ANCHOR_END: prefix_and_count

impl LiveView {
    /// Whether rows `offset..offset + limit` lie past a partial view's prefix.
    #[must_use]
    pub fn needs_full_order(&self, offset: u32, limit: u32) -> bool {
        let known = u32::try_from(self.keys.len()).unwrap_or(u32::MAX);
        self.pending_total.is_some() && offset.saturating_add(limit) > known
    }

    /// Swaps in a full order built from generation `generation`'s inputs,
    /// unless the view has changed since. Returns whether it did.
    pub fn complete(&mut self, keys: Vec<RowKey>, generation: u64) -> bool {
        if self.pending_total.is_none() || self.generation != generation {
            return false;
        }
        self.set_keys(keys);
        self.pending_total = None;
        true
    }
}

impl LiveViews {
    // ANCHOR: open_view
    /// Opens a view and builds its rows. A date-sorted, unthreaded folder
    /// view answers from its first rows; its full order follows in the
    /// background, and a window past the prefix builds it at once.
    ///
    /// # Errors
    ///
    /// [`MailboxError::InvalidView`] for a spec that can't be shown, or a
    /// store error if the rows can't be read.
    pub async fn open_view(
        self: &Arc<Self>,
        spec: ViewSpec,
        options: ViewOptions,
    ) -> Result<ViewHandle, MailboxError> {
        let fast = fast_folders(&spec, options);
        let mut view = LiveView::new(spec, options, self.tz.clone())?;
        let Some(folders) = fast else {
            view.rebuild(&self.readers, unix_now()).await?;
            return Ok(self.insert(view).await);
        };
        let descending = options.descending;
        let (keys, total) = self
            .readers
            .read(move |conn| prefix_and_count(conn, &folders, descending))
            .await?;
        view.inputs.now = unix_now();
        view.set_keys(keys);
        view.pending_total = Some(total);
        let handle = self.insert(view).await;
        let views = Arc::clone(self);
        tokio::spawn(async move { views.finish_order(handle).await });
        Ok(handle)
    }
    // ANCHOR_END: open_view

    /// After [`FINISH_DELAY`], builds a still-open partial view's full order
    /// off the registry lock, so windows keep being served meanwhile, then
    /// swaps it in if nothing changed.
    async fn finish_order(&self, handle: ViewHandle) {
        tokio::time::sleep(FINISH_DELAY).await;
        let snapshot = {
            let registry = self.registry.lock().await;
            registry.views.get(&handle).and_then(|entry| {
                let view = &entry.view;
                view.pending_total
                    .map(|_| (view.inputs.clone(), view.generation))
            })
        };
        let Some((inputs, generation)) = snapshot else {
            return;
        };
        match self
            .readers
            .read(move |conn| compute_keys(conn, &inputs))
            .await
        {
            Ok(keys) => {
                if let Some(entry) = self.registry.lock().await.views.get_mut(&handle) {
                    entry.view.complete(keys, generation);
                }
            }
            // A window past the prefix builds the order itself; nothing is lost.
            Err(error) => tracing::warn!(%error, "couldn't finish a view's order"),
        }
    }
}

#[cfg(test)]
#[path = "fast_open_tests.rs"]
mod tests;
