use mrv_types::{AccountId, AccountStatus, FolderId};

// ANCHOR: sync_events
/// Where the sync engine announces changes. `mrv-core` implements it on its
/// event bus as `CoreEvent::FolderTreeChanged` and friends; this crate sits
/// below the core, so it can't name `CoreEvent` itself (as `MailboxEvents`).
pub trait SyncEvents: Send + Sync {
    /// Folders were added, changed or removed for this account; the sidebar
    /// refetches its tree.
    fn folder_tree_changed(&self, account: AccountId);

    /// These folders' total or unread counts changed.
    fn folder_counts_changed(&self, folder_ids: &[FolderId]);

    /// The account's supervisor changed state; `error` says why it is
    /// offline or needs a sign-in.
    fn account_status_changed(
        &self,
        account: AccountId,
        status: AccountStatus,
        error: Option<&str>,
    );
}
// ANCHOR_END: sync_events

/// Drops every event, for callers with nobody listening.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoSyncEvents;

impl SyncEvents for NoSyncEvents {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}

    fn account_status_changed(
        &self,
        _account: AccountId,
        _status: AccountStatus,
        _error: Option<&str>,
    ) {
    }
}
