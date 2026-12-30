//! The event sinks B10 listens through: the supervisor reports mail to the
//! mailbox (as the core's `SyncEventSink` does), and the mailbox reports
//! each rebuilt view with the time it heard it.
use std::time::Instant;

use mrv_mailbox::{MailboxEvents, MailboxService};
use mrv_sync::SyncEvents;
use mrv_types::ViewHandle;
use mrv_types::{AccountId, AccountStatus, ConnectionState, FolderId, MessageId, SyncProgress};
use tokio::sync::{mpsc, watch};

/// The supervisor's sink: mail through the mailbox, its connection state kept.
pub struct SupervisorSink {
    pub mailbox: MailboxService,
    pub connection: watch::Sender<Option<ConnectionState>>,
}

impl MailboxEvents for SupervisorSink {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_ingested(ids);
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.mailbox.events().folder_counts_changed(folder_ids);
    }

    fn messages_removed(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_removed(ids);
    }

    fn messages_changed(&self, ids: &[MessageId]) {
        self.mailbox.events().messages_changed(ids);
    }
}

impl SyncEvents for SupervisorSink {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn account_status_changed(&self, _: AccountId, _: AccountStatus, _: Option<&str>) {}

    fn account_connection(&self, _account: AccountId, state: ConnectionState) {
        self.connection.send_replace(Some(state));
    }

    fn sync_progress(&self, _progress: SyncProgress) {}

    fn message_body_ready(&self, _id: MessageId) {}

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

/// The mailbox's own listener: `views_changed` is the core's
/// `MessagesChanged`, sent with the moment it was heard.
pub struct ViewsHeard(pub mpsc::UnboundedSender<(Instant, Vec<ViewHandle>)>);

impl MailboxEvents for ViewsHeard {
    fn messages_ingested(&self, _ids: &[MessageId]) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}

    fn views_changed(&self, views: &[ViewHandle]) {
        let _ = self.0.send((Instant::now(), views.to_vec()));
    }
}
