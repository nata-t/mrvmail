//! The first header sync against the fake server: batches newest first,
//! progress, the stored state, and resuming after a cut (9.2.5).
use std::io;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use mrv_imap::ImapError;
use mrv_mailbox::{MailboxEvents, PrepareContext};
use mrv_store::{
    AccountKind, NewAccount, NewRemoteFolder, Store, get_sync_state, insert_account,
    insert_remote_folder, uid_count,
};
use mrv_testkit::TempDataDir;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{
    AccountId, AccountStatus, FolderFlags, FolderId, MessageId, RemoteFolder, SelectInfo,
    SelectMode, SyncProgress, UidSet,
};

use super::*;
use crate::imap_backend::tests::backend;
use crate::{
    BackendError, FolderStatus, HeaderStream, ImapBackend, MailBackend, SyncError, SyncEvents,
};

fn message(n: u32) -> FakeMessage {
    FakeMessage::new(format!(
        "From: a{n}@example.org\r\nTo: bob@example.org\r\nSubject: Message {n}\r\n\
         Date: Mon, 01 Jan 2024 10:{:02}:00 +0000\r\nMessage-ID: <m{n}@example.org>\r\n\r\nBody {n}\r\n",
        n % 60
    ))
}

fn server_with(count: u32) -> FakeImap {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        for n in 1..=count {
            inbox.add_message(message(n));
        }
    }
    options
}

pub(crate) async fn store_with_inbox() -> (TempDataDir, Arc<Store>, SyncFolder) {
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let folder = store
        .writer()
        .write(|tx| {
            let account = NewAccount {
                kind: AccountKind::Imap,
                display_name: "alice",
                email: Some("alice@example.org"),
                created_at: 0,
            };
            let account = insert_account(tx, &account)?;
            let inbox = NewRemoteFolder {
                account_id: account,
                parent_id: None,
                name: "INBOX",
                remote_path: "INBOX",
                delimiter: Some('/'),
                flags: FolderFlags::INBOX,
                subscribed: true,
            };
            let id = insert_remote_folder(tx, &inbox)?;
            Ok(SyncFolder {
                id,
                account,
                path: "INBOX".into(),
            })
        })
        .await
        .unwrap();
    (dir, store, folder)
}

/// Every ingest batch and every progress report, in order.
#[derive(Default)]
pub(crate) struct Recorded {
    ingested: Mutex<Vec<Vec<MessageId>>>,
    progress: Mutex<Vec<SyncProgress>>,
    pub(crate) bodies_ready: Mutex<Vec<MessageId>>,
}

impl MailboxEvents for Recorded {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.ingested.lock().unwrap().push(ids.to_vec());
    }

    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}

impl SyncEvents for Recorded {
    fn folder_tree_changed(&self, _account: AccountId) {}

    fn account_status_changed(&self, _: AccountId, _: AccountStatus, _: Option<&str>) {}

    fn sync_progress(&self, progress: SyncProgress) {
        self.progress.lock().unwrap().push(progress);
    }

    fn message_body_ready(&self, id: MessageId) {
        self.bodies_ready.lock().unwrap().push(id);
    }

    fn as_mailbox_events(&self) -> &dyn MailboxEvents {
        self
    }
}

/// The real backend, but the connection "drops" on the `limit + 1`th
/// header batch: the sync dies half-way, as a killed app would.
struct CutAfter {
    inner: ImapBackend,
    fetches: AtomicUsize,
    limit: usize,
}

#[async_trait::async_trait]
impl MailBackend for CutAfter {
    async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError> {
        self.inner.list_folders().await
    }

    async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError> {
        self.inner.folder_status(path).await
    }

    async fn select(&self, path: &str, mode: SelectMode) -> Result<SelectInfo, BackendError> {
        self.inner.select(path, mode).await
    }

    async fn search_all_uids(&self, path: &str) -> Result<UidSet, BackendError> {
        self.inner.search_all_uids(path).await
    }

    async fn fetch_headers(
        &self,
        path: &str,
        uids: &UidSet,
    ) -> Result<HeaderStream<'_>, BackendError> {
        if self.fetches.fetch_add(1, Ordering::SeqCst) >= self.limit {
            let reset = io::Error::from(io::ErrorKind::ConnectionReset);
            return Err(BackendError::Imap(ImapError::Network(reset)));
        }
        self.inner.fetch_headers(path, uids).await
    }
}

async fn run(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
    events: &Recorded,
) -> Result<InitialSyncReport, SyncError> {
    let prepare = PrepareContext::default();
    let mut sizes = AdaptiveSize::headers();
    let mut cx = SyncContext {
        events,
        prepare: &prepare,
        sizes: &mut sizes,
    };
    initial_sync(backend, store, folder, &mut cx).await
}

async fn uid_of(store: &Store, id: MessageId) -> u32 {
    store
        .readers()
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT remote_uid FROM message_locations WHERE message_id = ?1",
                [id.0],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn five_thousand_headers_arrive_newest_first_in_batches() {
    let (_dir, store, folder) = store_with_inbox().await;
    let (_server, backend) = backend(server_with(5_000)).await;
    let events = Recorded::default();
    let report = run(&backend, &store, &folder, &events).await.unwrap();
    assert_eq!((report.total, report.fetched), (5_000, 5_000));
    assert!(report.batches >= 2, "{report:?}");
    let folder_id = folder.id;
    let stored = store
        .readers()
        .read(move |c| uid_count(c, folder_id))
        .await
        .unwrap();
    assert_eq!(stored, 5_000);

    let batches = events.ingested.lock().unwrap().clone();
    assert_eq!(batches.len(), report.batches);
    let first_uid = uid_of(&store, batches[0][0]).await;
    assert!(first_uid > 4_500, "newest first, got UID {first_uid}");
    let progress = events.progress.lock().unwrap().clone();
    assert_eq!(progress.len(), report.batches);
    assert!(progress.windows(2).all(|p| p[0].done < p[1].done));
    assert_eq!(
        (progress.last().unwrap().done, progress[0].total),
        (5_000, 5_000)
    );

    let state = store
        .readers()
        .read(move |c| get_sync_state(c, folder_id))
        .await
        .unwrap()
        .unwrap();
    assert!(state.uid_validity.is_some());
    assert_eq!(state.uid_next, Some(5_001));
    assert!(
        state.highest_modseq.is_some(),
        "ModernDovecot has CONDSTORE"
    );
    assert!(state.last_full_sync_at.is_some() && state.last_error.is_none());
}

// Killed after the first batch, the next run fetches only what is missing
// and the folder ends up whole, with no row twice.
#[tokio::test]
async fn an_interrupted_sync_resumes_where_it_stopped() {
    let (_dir, store, folder) = store_with_inbox().await;
    let (_server, inner) = backend(server_with(1_200)).await;
    let cut = CutAfter {
        inner,
        fetches: AtomicUsize::new(0),
        limit: 1,
    };
    let events = Recorded::default();
    let failed = run(&cut, &store, &folder, &events).await.unwrap_err();
    assert!(matches!(
        failed,
        SyncError::Backend(BackendError::Imap(ImapError::Network(_)))
    ));
    let folder_id = folder.id;
    let after_cut = store
        .readers()
        .read(move |c| uid_count(c, folder_id))
        .await
        .unwrap();
    assert_eq!(after_cut, 500, "one batch of the newest UIDs was committed");
    let state = store
        .readers()
        .read(move |c| get_sync_state(c, folder_id))
        .await
        .unwrap()
        .unwrap();
    assert!(state.uid_validity.is_some() && state.last_sync_at.is_none());

    let report = run(&cut.inner, &store, &folder, &events).await.unwrap();
    assert_eq!((report.total, report.fetched), (1_200, 700));
    let (uids, messages): (u32, i64) = store
        .readers()
        .read(move |c| {
            let messages = c.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?;
            Ok((uid_count(c, folder_id)?, messages))
        })
        .await
        .unwrap();
    assert_eq!((uids, messages), (1_200, 1_200));
}
