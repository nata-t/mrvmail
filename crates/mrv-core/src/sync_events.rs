//! Where an account supervisor reports. Mail changes go through the mailbox
//! service's events, so open message lists rebuild and the UI hears
//! `MessagesChanged` for synced mail as it does for imports (Phase 4.6.6);
//! everything else goes straight to the bus.
use mrv_mailbox::{MailboxEvents, MailboxService};
use mrv_sync::SyncEvents;
use mrv_types::{
    AccountId, AccountStatus, ConnectionState, FolderId, MessageId, SyncProgress, ViewHandle,
};

use crate::EventBus;

// ANCHOR: sync_event_sink
/// The supervisors' event sink: mail through the mailbox, the rest on the bus.
pub(crate) struct SyncEventSink {
    pub(crate) bus: EventBus,
    pub(crate) mailbox: MailboxService,
}

impl MailboxEvents for SyncEventSink {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_ingested(ids);
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.mailbox.events().folder_counts_changed(folder_ids);
    }

    fn views_changed(&self, views: &[ViewHandle]) {
        self.mailbox.events().views_changed(views);
    }

    fn messages_removed(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_removed(ids);
    }

    fn messages_changed(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_changed(ids);
    }
}
// ANCHOR_END: sync_event_sink

impl SyncEvents for SyncEventSink {
    fn folder_tree_changed(&self, account: AccountId) {
        self.bus.folder_tree_changed(account);
    }

    fn account_status_changed(
        &self,
        account: AccountId,
        status: AccountStatus,
        error: Option<&str>,
    ) {
        self.bus.account_status_changed(account, status, error);
    }

    fn account_connection(&self, account: AccountId, state: ConnectionState) {
        self.bus.account_connection(account, state);
    }

    fn needs_sign_in(&self, account: AccountId) {
        SyncEvents::needs_sign_in(&self.bus, account);
    }

    fn sync_progress(&self, progress: SyncProgress) {
        self.bus.sync_progress(progress);
    }

    fn message_body_ready(&self, id: MessageId) {
        self.bus.message_body_ready(id);
    }

    fn account_synced(&self, account: AccountId) {
        self.bus.account_synced(account);
    }

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

#[cfg(test)]
#[path = "sync_events_tests.rs"]
mod tests;
