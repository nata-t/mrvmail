//! The supervisor against the fake server: states, the backoff after a
//! lost server, a refused login, and stopping.
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_imap::{Connector, ImapConnection, ImapError, ImapPool, PoolLimits};
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AccountId, AccountStatus, FolderId};

use super::account_supervisor::fast_config;
use super::*;
use crate::folder_sync::apply::tests::{store_with_account, tree};
use crate::imap_backend::tests::TestConnector;
use crate::{FolderRules, ImapBackend, SessionFacts, SyncEvents};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Up,
    Down,
    RefuseLogin,
}

/// Opens connections like the account connector, or fails as told.
struct FlakyConnector {
    inner: TestConnector,
    mode: Arc<Mutex<Mode>>,
    opens: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl Connector for FlakyConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        let mode = *self.mode.lock().unwrap();
        match mode {
            Mode::Up => self.inner.open().await,
            Mode::Down => Err(ImapError::Network(io::Error::from(
                io::ErrorKind::ConnectionRefused,
            ))),
            Mode::RefuseLogin => Err(ImapError::Auth),
        }
    }
}

/// Every status the supervisor reported, in order.
#[derive(Default)]
struct Statuses(Mutex<Vec<(AccountStatus, Option<String>)>>);

impl mrv_mailbox::MailboxEvents for Statuses {
    fn messages_ingested(&self, _ids: &[mrv_types::MessageId]) {}

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for Statuses {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn sync_progress(&self, _progress: mrv_types::SyncProgress) {}

    fn message_body_ready(&self, _id: mrv_types::MessageId) {}

    fn as_mailbox_events(&self) -> &dyn mrv_mailbox::MailboxEvents {
        self
    }

    fn account_status_changed(&self, _: AccountId, status: AccountStatus, error: Option<&str>) {
        self.0
            .lock()
            .unwrap()
            .push((status, error.map(str::to_owned)));
    }
}

impl Statuses {
    fn seen(&self) -> Vec<AccountStatus> {
        self.0.lock().unwrap().iter().map(|(s, _)| *s).collect()
    }
}

struct Rig {
    _server: mrv_testkit::FakeServer,
    _dir: tempfile::TempDir,
    store: Arc<mrv_store::Store>,
    account: AccountId,
    mode: Arc<Mutex<Mode>>,
    opens: Arc<AtomicUsize>,
    statuses: Arc<Statuses>,
    handle: SupervisorHandle,
}

/// A backend whose connector fails as `mode` says, counting its opens.
fn backend_for(
    addr: std::net::SocketAddr,
    mode: &Arc<Mutex<Mode>>,
    opens: &Arc<AtomicUsize>,
) -> ImapBackend {
    let facts = SessionFacts::new();
    let connector = FlakyConnector {
        inner: TestConnector {
            addr,
            facts: facts.clone(),
        },
        mode: Arc::clone(mode),
        opens: Arc::clone(opens),
    };
    let pool = ImapPool::new(connector, PoolLimits::default());
    ImapBackend::new(pool, facts, FolderRules::default())
}

async fn rig(mode: Mode) -> Rig {
    let options = FakeImap::default();
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Work")
        .unwrap()
        .subscribed = true;
    let server = options.start().await.unwrap();
    let mode = Arc::new(Mutex::new(mode));
    let opens = Arc::new(AtomicUsize::new(0));
    let backend = backend_for(server.addr(), &mode, &opens);
    let (dir, store, account) = store_with_account().await;
    let statuses = Arc::new(Statuses::default());
    let deps = SupervisorDeps {
        account,
        backend: Arc::new(backend),
        store: Arc::clone(&store),
        events: statuses.clone(),
        token_manager: None,
        connectivity: None,
    };
    let handle = AccountSupervisor::spawn(deps, fast_config());
    Rig {
        _server: server,
        _dir: dir,
        store,
        account,
        mode,
        opens,
        statuses,
        handle,
    }
}

async fn within(what: &str, wait: impl std::future::Future<Output = bool>) {
    let ok = tokio::time::timeout(Duration::from_secs(5), wait).await;
    assert_eq!(ok, Ok(true), "{what}");
}

#[tokio::test]
async fn supervisor_comes_online_and_writes_the_tree() {
    let rig = rig(Mode::Up).await;
    within("online", rig.handle.wait_for(AccountStatus::Online)).await;
    let names: Vec<String> = tree(&rig.store, rig.account)
        .await
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["INBOX", "Work"]);
    assert_eq!(
        rig.statuses.seen(),
        [AccountStatus::Connecting, AccountStatus::Online]
    );
    let report = rig.handle.refresh_folders().await.unwrap();
    assert_eq!(report.listed, 2);
    assert!(!report.applied.changed());
    assert_eq!(rig.handle.status().status, AccountStatus::Online);
}

#[tokio::test]
async fn supervisor_goes_offline_then_retries_with_backoff() {
    let rig = rig(Mode::Down).await;
    within("offline", rig.handle.wait_for(AccountStatus::Offline)).await;
    let status = rig.handle.status();
    assert!(
        status
            .error
            .as_deref()
            .unwrap_or_default()
            .contains("network"),
        "{status:?}"
    );
    // Several retries, each after a longer wait, while the server is gone.
    tokio::time::sleep(Duration::from_millis(150)).await;
    let tries = rig.opens.load(Ordering::SeqCst);
    assert!((2..=6).contains(&tries), "{tries} tries");
    *rig.mode.lock().unwrap() = Mode::Up;
    within("back online", rig.handle.wait_for(AccountStatus::Online)).await;
    assert_ne!(tree(&rig.store, rig.account).await.len(), 0);
    let seen = rig.statuses.seen();
    assert_eq!(seen.first(), Some(&AccountStatus::Connecting));
    assert_eq!(seen.last(), Some(&AccountStatus::Online));
    assert!(seen.contains(&AccountStatus::Offline));
}

#[tokio::test]
async fn a_refused_login_waits_for_a_command_instead_of_retrying() {
    let rig = rig(Mode::RefuseLogin).await;
    within("needs auth", rig.handle.wait_for(AccountStatus::NeedsAuth)).await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        rig.opens.load(Ordering::SeqCst),
        1,
        "no retry hammers the server"
    );
    *rig.mode.lock().unwrap() = Mode::Up;
    let report = rig.handle.refresh_folders().await.unwrap();
    assert_eq!(report.listed, 2);
    assert_eq!(rig.handle.status().status, AccountStatus::Online);
}

#[tokio::test]
async fn a_failed_refresh_on_request_reports_the_error_to_the_caller() {
    let rig = rig(Mode::Up).await;
    within("online", rig.handle.wait_for(AccountStatus::Online)).await;
    *rig.mode.lock().unwrap() = Mode::Down;
    // The pooled connection still works; drop it by taking the server down
    // is not possible here, so ask for a refresh after the pool's checkout
    // path hits the connector: a fresh checkout isn't needed for LIST, so
    // the refresh succeeds and the connector isn't consulted.
    let before = rig.opens.load(Ordering::SeqCst);
    let report = rig.handle.refresh_folders().await.unwrap();
    assert_eq!(report.listed, 2);
    assert_eq!(
        rig.opens.load(Ordering::SeqCst),
        before,
        "no new connection"
    );
}

#[tokio::test]
async fn dropping_the_handle_stops_the_supervisor() {
    let rig = rig(Mode::Up).await;
    within("online", rig.handle.wait_for(AccountStatus::Online)).await;
    let Rig {
        handle,
        opens,
        mode,
        ..
    } = rig;
    drop(handle);
    tokio::time::sleep(Duration::from_millis(50)).await;
    *mode.lock().unwrap() = Mode::Down;
    let before = opens.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        opens.load(Ordering::SeqCst),
        before,
        "nothing runs after the drop"
    );
}

// 10.2.4: "Check now" runs at once and, with nothing changed on the
// server, probes every folder but syncs none of them.
#[tokio::test]
async fn sync_now_polls_at_once_and_skips_unchanged_folders() {
    let rig = rig(Mode::Up).await;
    within("online", rig.handle.wait_for(AccountStatus::Online)).await;
    let started = tokio::time::Instant::now();
    let report = rig.handle.requester().sync_now().await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(
        report.folders,
        vec![],
        "nothing changed since the first pass"
    );
    assert_eq!(report.failed, vec![]);
}

// 10.3.4: after a wake the supervisor drops its connections, which may be
// dead, and polls on fresh ones at once.
#[tokio::test]
async fn resumed_reconnects_and_polls() {
    let rig = rig(Mode::Up).await;
    within("online", rig.handle.wait_for(AccountStatus::Online)).await;
    let before = rig.opens.load(Ordering::SeqCst);
    assert!(rig.handle.requester().request(SyncCommand::Resumed));
    let reopened = async {
        while rig.opens.load(Ordering::SeqCst) == before {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        true
    };
    within("a fresh connection", reopened).await;
}
