//! `SyncProgress` at most ten times a second per folder, so a 50k-message
//! sync doesn't flood the webview; the report that completes a folder
//! always goes through.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use mrv_mailbox::MailboxEvents;
use mrv_types::{AccountId, AccountStatus, FolderId, MessageId, SyncProgress};

use crate::SyncEvents;

/// The least time between two progress events for one folder.
pub const PROGRESS_EVERY: Duration = Duration::from_millis(100);

/// Wraps a listener and thins its progress events.
pub struct ThrottledEvents {
    inner: Arc<dyn SyncEvents>,
    last: Mutex<HashMap<FolderId, Instant>>,
}

impl ThrottledEvents {
    #[must_use]
    pub fn new(inner: Arc<dyn SyncEvents>) -> Self {
        Self {
            inner,
            last: Mutex::new(HashMap::new()),
        }
    }

    /// Whether this report may go out now.
    fn admit(&self, progress: SyncProgress) -> bool {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        let finished = progress.total > 0 && progress.done >= progress.total;
        let due = last
            .get(&progress.folder)
            .is_none_or(|at| now.duration_since(*at) >= PROGRESS_EVERY);
        if finished || due {
            last.insert(progress.folder, now);
            return true;
        }
        false
    }
}

impl MailboxEvents for ThrottledEvents {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.inner.messages_ingested(ids);
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.inner.folder_counts_changed(folder_ids);
    }

    fn views_changed(&self, views: &[mrv_types::ViewHandle]) {
        self.inner.views_changed(views);
    }

    fn messages_removed(&self, ids: &[MessageId]) {
        self.inner.messages_removed(ids);
    }

    fn messages_changed(&self, ids: &[MessageId]) {
        self.inner.messages_changed(ids);
    }
}

impl SyncEvents for ThrottledEvents {
    fn folder_tree_changed(&self, account: AccountId) {
        self.inner.folder_tree_changed(account);
    }

    fn account_status_changed(
        &self,
        account: AccountId,
        status: AccountStatus,
        error: Option<&str>,
    ) {
        self.inner.account_status_changed(account, status, error);
    }

    fn needs_sign_in(&self, account: AccountId) {
        self.inner.needs_sign_in(account);
    }

    fn account_connection(&self, account: AccountId, state: mrv_types::ConnectionState) {
        self.inner.account_connection(account, state);
    }

    // ANCHOR: throttled_progress
    fn sync_progress(&self, progress: SyncProgress) {
        if self.admit(progress) {
            self.inner.sync_progress(progress);
        }
    }
    // ANCHOR_END: throttled_progress

    fn message_body_ready(&self, id: MessageId) {
        self.inner.message_body_ready(id);
    }

    fn account_synced(&self, account: AccountId) {
        self.inner.account_synced(account);
    }

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}
