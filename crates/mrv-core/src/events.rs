use mrv_accounts::AccountEvents;
use mrv_jobs::{JobEvents, JobRef};
use mrv_mailbox::MailboxEvents;
use mrv_sync::SyncEvents;
use mrv_types::{
    AccountId, AccountStatus, ConnectionState, FolderId, JobId, MessageId, SetupId, SetupStage,
    SyncProgress, ViewHandle,
};
use serde::Serialize;
use tokio::sync::broadcast;

/// Everything the core announces. Each phase adds the variants it names in
/// 02-architecture; the desktop app forwards them to the webview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "type")]
pub enum CoreEvent {
    Started,
    /// A setting was written. `scope` is its stored text: `app` or `account:<id>`.
    SettingChanged {
        scope: String,
        key: String,
    },
    /// Rows changed in these open views: new mail matched their filters and
    /// they were rebuilt. The UI refetches their windows.
    MessagesChanged {
        view_ids: Vec<ViewHandle>,
    },
    /// New messages were committed, from any ingest path (import now; sync,
    /// POP3 and Exchange later). The indexing pipeline starts here.
    MessagesIngested {
        ids: Vec<MessageId>,
    },
    /// Messages deleted because the server no longer has them (a sync).
    /// Like `MessagesIngested`, it stays inside the core.
    MessagesRemoved {
        ids: Vec<MessageId>,
    },
    /// A running job's progress, at most ten times a second. `done` and
    /// `total` are in the job's own units (bytes for an import).
    JobProgress {
        job_id: JobId,
        kind: String,
        done: u64,
        total: u64,
    },
    /// A job ended: done (`ok`), failed or cancelled (`error` says which).
    JobFinished {
        job_id: JobId,
        kind: String,
        ok: bool,
        error: Option<String>,
    },
    /// Total or unread counts changed for these folders.
    FolderCountsChanged {
        folder_ids: Vec<FolderId>,
    },
    /// Folders were added, changed or removed for this account (a folder
    /// refresh, 8.6); the sidebar refetches its tree.
    FolderTreeChanged {
        account: AccountId,
    },
    /// A folder sync moved on (9.2); the status footer shows it.
    SyncProgress {
        progress: SyncProgress,
    },
    /// A message's body was downloaded (9.7); the reader can load it.
    MessageBodyReady {
        id: MessageId,
    },
    /// Every folder of the account was synced once more (9.9.1); the
    /// prefetch job is queued. Stays inside the core.
    AccountSynced {
        account: AccountId,
    },
    /// What these messages may load from the network changed: their open
    /// bodies reload. Empty means every message (a sender or domain rule).
    RemoteContentChanged {
        message_ids: Vec<MessageId>,
    },
    /// An account was added, edited or removed; the sidebar refetches the list.
    AccountsChanged,
    /// An account setup moved on: looking up, guessing, verifying, done.
    AccountSetupProgress {
        setup_id: SetupId,
        stage: SetupStage,
    },
    /// An account's sign-in stopped working: the sidebar shows a warning and
    /// a toast offers "Sign in again".
    AccountNeedsAuth {
        account: AccountId,
    },
    /// The account's supervisor is connecting, online, offline or waiting
    /// for a sign-in; `error` says why (8.6.5).
    AccountStatusChanged {
        account: AccountId,
        status: AccountStatus,
        error: Option<String>,
    },
    /// New mail to announce (10.4.5); the app shows it as a desktop
    /// notification. Stays out of the webview.
    NewMail {
        notice: crate::NewMailNotice,
    },
    /// The unread total on the tray badge changed (10.5.2), at most every
    /// 500 ms. Stays out of the webview.
    UnreadTotalChanged {
        count: u32,
    },
    /// The computer went online or offline (10.3.3); the sync status says
    /// "Offline" and nothing is tried until it is back.
    ConnectivityChanged {
        online: bool,
    },
    /// How the account is kept current: in IDLE, polling, offline or
    /// waiting to reconnect (10.1.6); the sync status shows it.
    AccountConnection {
        account: AccountId,
        state: ConnectionState,
    },
}

/// Fan-out of [`CoreEvent`]s to any number of listeners. A listener that
/// falls more than `capacity` events behind skips ahead and is told so.
#[derive(Debug, Clone)]
pub struct EventBus {
    sender: broadcast::Sender<CoreEvent>,
}

impl EventBus {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    /// Sends to every current listener. With no listeners the event is
    /// dropped, which is fine: events announce changes, the database holds state.
    pub fn emit(&self, event: CoreEvent) {
        let _ = self.sender.send(event);
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.sender.subscribe()
    }
}

// ANCHOR: mailbox_events_for_bus
/// The mailbox crate sits below the core, so it reports through this trait
/// and the bus turns each call into a [`CoreEvent`].
impl MailboxEvents for EventBus {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.emit(CoreEvent::MessagesIngested { ids: ids.to_vec() });
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.emit(CoreEvent::FolderCountsChanged {
            folder_ids: folder_ids.to_vec(),
        });
    }

    fn views_changed(&self, views: &[ViewHandle]) {
        self.emit(CoreEvent::MessagesChanged {
            view_ids: views.to_vec(),
        });
    }

    fn messages_removed(&self, ids: &[MessageId]) {
        self.emit(CoreEvent::MessagesRemoved { ids: ids.to_vec() });
    }
}
// ANCHOR_END: mailbox_events_for_bus

/// The sync engine reports through this trait, like the mailbox.
impl SyncEvents for EventBus {
    fn folder_tree_changed(&self, account: AccountId) {
        self.emit(CoreEvent::FolderTreeChanged { account });
    }

    fn account_status_changed(
        &self,
        account: AccountId,
        status: AccountStatus,
        error: Option<&str>,
    ) {
        self.emit(CoreEvent::AccountStatusChanged {
            account,
            status,
            error: error.map(str::to_owned),
        });
    }

    fn needs_sign_in(&self, account: AccountId) {
        self.emit(CoreEvent::AccountNeedsAuth { account });
    }

    fn account_connection(&self, account: AccountId, state: ConnectionState) {
        self.emit(CoreEvent::AccountConnection { account, state });
    }

    fn sync_progress(&self, progress: SyncProgress) {
        self.emit(CoreEvent::SyncProgress { progress });
    }

    fn message_body_ready(&self, id: MessageId) {
        self.emit(CoreEvent::MessageBodyReady { id });
    }

    fn account_synced(&self, account: AccountId) {
        self.emit(CoreEvent::AccountSynced { account });
    }

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

/// Accounts report through this trait, like the mailbox.
impl AccountEvents for EventBus {
    fn accounts_changed(&self) {
        self.emit(CoreEvent::AccountsChanged);
    }

    fn setup_progress(&self, setup_id: SetupId, stage: SetupStage) {
        self.emit(CoreEvent::AccountSetupProgress { setup_id, stage });
    }

    fn account_needs_auth(&self, account: AccountId) {
        self.emit(CoreEvent::AccountNeedsAuth { account });
    }
}

/// Jobs report through this trait, like the mailbox.
impl JobEvents for EventBus {
    fn job_progress(&self, job: JobRef<'_>, done: u64, total: u64) {
        self.emit(CoreEvent::JobProgress {
            job_id: job.id,
            kind: job.kind.to_owned(),
            done,
            total,
        });
    }

    fn job_finished(&self, job: JobRef<'_>, error: Option<&str>) {
        self.emit(CoreEvent::JobFinished {
            job_id: job.id,
            kind: job.kind.to_owned(),
            ok: error.is_none(),
            error: error.map(str::to_owned),
        });
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
