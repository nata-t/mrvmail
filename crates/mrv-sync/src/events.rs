use mrv_mailbox::MailboxEvents;
use mrv_types::{AccountId, AccountStatus, ConnectionState, FolderId, MessageId, SyncProgress};

// ANCHOR: sync_events
/// Where the sync engine announces changes. `mrv-core` implements it on its
/// event bus as `CoreEvent::FolderTreeChanged` and friends; this crate sits
/// below the core, so it can't name `CoreEvent` itself (as `MailboxEvents`,
/// which it extends: ingest from a sync reports through the same bus).
pub trait SyncEvents: MailboxEvents {
    /// Folders were added, changed or removed for this account; the sidebar
    /// refetches its tree.
    fn folder_tree_changed(&self, account: AccountId);

    /// The account's supervisor changed state; `error` says why it is
    /// offline or needs a sign-in.
    fn account_status_changed(
        &self,
        account: AccountId,
        status: AccountStatus,
        error: Option<&str>,
    );

    /// How the account is kept current changed: IDLE, polling, waiting
    /// to reconnect (10.1.6).
    fn account_connection(&self, _account: AccountId, _state: ConnectionState) {}

    /// The server refused the login (10.3.2): the UI offers "Sign in
    /// again", and the account waits for it.
    fn needs_sign_in(&self, _account: AccountId) {}

    /// A folder sync moved on: "Syncing Inbox — 12,400 of 50,000".
    fn sync_progress(&self, progress: SyncProgress);

    /// A message's body is stored now (whole or partial); the reader can
    /// load it.
    fn message_body_ready(&self, id: MessageId);

    /// Every folder of the account was synced once more; the prefetch job
    /// may have new headers to download (9.8.3).
    fn account_synced(&self, _account: AccountId) {}

    /// The same listener as ingest sees it.
    fn as_mailbox_events(&self) -> &dyn MailboxEvents;
}
// ANCHOR_END: sync_events

/// Drops every event, for callers with nobody listening.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoSyncEvents;

impl MailboxEvents for NoSyncEvents {
    fn messages_ingested(&self, _ids: &[MessageId]) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for NoSyncEvents {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn account_status_changed(
        &self,
        _account: AccountId,
        _status: AccountStatus,
        _error: Option<&str>,
    ) {
    }

    fn sync_progress(&self, _progress: SyncProgress) {}

    fn message_body_ready(&self, _id: MessageId) {}

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}
