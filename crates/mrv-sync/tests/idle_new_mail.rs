//! New mail through IDLE (10.1.6): the supervisor starts its IDLE loop on
//! the Inbox, the server gets a message, and its ingest is announced
//! within 3 s, without waiting for the 10-minute poll.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_mailbox::MailboxEvents;
use mrv_sync::{
    AccountSupervisor, MailBackend, SupervisorConfig, SupervisorDeps, SupervisorHandle, SyncEvents,
};
use mrv_testkit::fake_imap::extensions::IdleHub;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AccountId, AccountStatus, ConnectionState, FolderId, MessageId, SyncProgress};
use support::{Rig, message};
use tokio::sync::mpsc;

/// Forwards ingests and connection states to the test.
struct Recorder {
    ingested: mpsc::UnboundedSender<Vec<MessageId>>,
    states: Mutex<Vec<ConnectionState>>,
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

/// Starts a supervisor on `rig`, recording into a new [`Recorder`].
fn supervise(rig: &Rig) -> (Arc<Recorder>, Ingested, SupervisorHandle) {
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
    };
    let handle = AccountSupervisor::spawn(deps, SupervisorConfig::default());
    (events, ingested, handle)
}

type Ingested = mpsc::UnboundedReceiver<Vec<MessageId>>;

async fn until_idling(hub: &IdleHub) {
    let wait = async {
        while hub.idling("INBOX") == 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), wait)
        .await
        .unwrap();
}

#[tokio::test]
async fn idle_new_mail_is_ingested_within_3_s() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let hub = options.idle.clone();
    let rig = Rig::start(options, vec![message(1, 2)]).await;
    let (events, mut ingested, _handle) = supervise(&rig);

    // The first pass ingests message 1, then the Inbox connection idles.
    tokio::time::timeout(Duration::from_secs(10), ingested.recv())
        .await
        .unwrap();
    until_idling(&hub).await;
    assert!(
        events
            .states
            .lock()
            .unwrap()
            .contains(&ConnectionState::Idle)
    );

    rig.on_server(|inbox| {
        inbox.add_message(message(2, 2));
    });
    let started = tokio::time::Instant::now();
    let ids = tokio::time::timeout(Duration::from_secs(3), ingested.recv())
        .await
        .expect("the new message is ingested within 3 s")
        .unwrap();
    assert_eq!(ids.len(), 1);
    println!("ingested {:?} after the append", started.elapsed());
}
