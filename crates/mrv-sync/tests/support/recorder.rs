//! A supervisor on a [`Rig`] with its events recorded, for the push tests.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_mailbox::MailboxEvents;
use mrv_net::Connectivity;
use mrv_sync::{
    AccountSupervisor, MailBackend, SupervisorConfig, SupervisorDeps, SupervisorHandle, SyncEvents,
};
use mrv_testkit::fake_imap::extensions::IdleHub;
use mrv_types::{AccountId, AccountStatus, ConnectionState, FolderId, MessageId, SyncProgress};
use tokio::sync::{mpsc, watch};

use super::Rig;

/// Forwards ingests and connection states to the test.
pub struct Recorder {
    ingested: mpsc::UnboundedSender<Vec<MessageId>>,
    pub states: Mutex<Vec<ConnectionState>>,
}

impl MailboxEvents for Recorder {
    fn messages_ingested(&self, ids: &[MessageId]) {
        let _ = self.ingested.send(ids.to_vec());
    }

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for Recorder {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn account_status_changed(&self, _: AccountId, _: AccountStatus, _: Option<&str>) {}

    fn account_connection(&self, _account: AccountId, state: ConnectionState) {
        self.states.lock().unwrap().push(state);
    }

    fn sync_progress(&self, _progress: SyncProgress) {}

    fn message_body_ready(&self, _id: MessageId) {}

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

/// What ingests send, batch by batch.
pub type Ingested = mpsc::UnboundedReceiver<Vec<MessageId>>;

/// Starts a supervisor on `rig`, recording into a new [`Recorder`].
pub fn supervise(rig: &Rig) -> (Arc<Recorder>, Ingested, SupervisorHandle) {
    supervise_with(rig, None, SupervisorConfig::default())
}

/// [`supervise`] following `connectivity`, with `config`.
pub fn supervise_with(
    rig: &Rig,
    connectivity: Option<watch::Receiver<Connectivity>>,
    config: SupervisorConfig,
) -> (Arc<Recorder>, Ingested, SupervisorHandle) {
    let (tx, ingested) = mpsc::unbounded_channel();
    let events = Arc::new(Recorder {
        ingested: tx,
        states: Mutex::new(Vec::new()),
    });
    let deps = SupervisorDeps {
        account: rig.folder.account,
        backend: Arc::clone(&rig.backend) as Arc<dyn MailBackend>,
        store: Arc::clone(&rig.store),
        events: Arc::clone(&events) as Arc<dyn SyncEvents>,
        token_manager: None,
        connectivity,
    };
    let handle = AccountSupervisor::spawn(deps, config);
    (events, ingested, handle)
}

/// Waits up to 10 s for a session idling in INBOX.
pub async fn until_idling(hub: &IdleHub) {
    until(|| hub.idling("INBOX") > 0).await;
}

/// Waits up to 10 s for `done`.
pub async fn until(done: impl Fn() -> bool) {
    let wait = async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), wait)
        .await
        .unwrap();
}
