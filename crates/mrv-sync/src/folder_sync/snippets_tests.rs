//! Snippets from previews against the fake server, after a header sync.
use std::sync::Arc;

use mrv_jobs::{JobContext, JobHandler, JobRow, JobState, NoJobEvents, ProgressReporter};
use mrv_mailbox::PrepareContext;
use mrv_store::Store;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AccountId, CancelToken, JobId};

use super::super::initial_sync_tests::{Recorded, store_with_inbox};
use super::*;
use crate::imap_backend::tests::backend;
use crate::{AdaptiveSize, ImapBackend, SyncContext, initial_sync};

const PLAIN: &str = "From: a@example.org\r\nSubject: Plain\r\nMessage-ID: <p@example.org>\r\n\
Content-Type: text/plain; charset=utf-8\r\n\r\n> quoted line\r\nHello there, this is the body.\r\n-- \r\nsig\r\n";

const ALTERNATIVE: &str = "From: b@example.org\r\nSubject: Alt\r\nMessage-ID: <q@example.org>\r\n\
Content-Type: multipart/alternative; boundary=\"x\"\r\n\r\n--x\r\nContent-Type: text/plain\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\r\nCaf=C3=A9 au lait\r\n--x\r\nContent-Type: text/html\r\n\r\n<p>Caf&eacute;</p>\r\n--x--\r\n";

const IMAGE_ONLY: &str = "From: c@example.org\r\nSubject: Pic\r\nMessage-ID: <r@example.org>\r\n\
Content-Type: image/png\r\nContent-Transfer-Encoding: base64\r\n\r\nAAAA\r\n";

async fn synced() -> (
    mrv_testkit::TempDataDir,
    Arc<Store>,
    SyncFolder,
    mrv_testkit::FakeServer,
    ImapBackend,
) {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        for raw in [PLAIN, ALTERNATIVE, IMAGE_ONLY] {
            inbox.add_message(FakeMessage::new(raw));
        }
    }
    let (dir, store, folder) = store_with_inbox().await;
    let (server, backend) = backend(options).await;
    let prepare = PrepareContext::default();
    let mut sizes = AdaptiveSize::headers();
    let events = Recorded::default();
    let mut cx = SyncContext {
        events: &events,
        prepare: &prepare,
        sizes: &mut sizes,
    };
    initial_sync(&backend, &store, &folder, &mut cx)
        .await
        .unwrap();
    (dir, store, folder, server, backend)
}

async fn snippets(store: &Store) -> Vec<Option<String>> {
    store
        .readers()
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT m.snippet FROM messages m JOIN message_locations l ON l.message_id = m.id
                 ORDER BY l.remote_uid",
            )?;
            let rows = stmt.query_map([], |row| row.get(0))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .await
        .unwrap()
}

// kBodyStart: the preview of each body becomes the snippet; quotes and
// signatures drop out, quoted-printable is decoded, a message with no text
// gets an empty snippet rather than staying in the queue.
#[tokio::test]
async fn previews_fill_the_snippets_once() {
    let (_dir, store, folder, _server, backend) = synced().await;
    assert_eq!(snippets(&store).await, vec![None, None, None]);
    assert_eq!(fill_snippets(&backend, &store, &folder).await.unwrap(), 3);
    let filled = snippets(&store).await;
    assert_eq!(filled[0].as_deref(), Some("Hello there, this is the body."));
    assert_eq!(filled[1].as_deref(), Some("Café au lait"));
    assert_eq!(filled[2].as_deref(), Some(""));
    assert_eq!(fill_snippets(&backend, &store, &folder).await.unwrap(), 0);
}

struct OneBackend(Arc<dyn MailBackend>);

impl BackendSource for OneBackend {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        Some(Arc::clone(&self.0))
    }
}

#[tokio::test]
async fn the_job_walks_the_account_and_stops_when_done() {
    let (_dir, store, folder, _server, backend) = synced().await;
    let job = SnippetsJob::new(Arc::clone(&store), Arc::new(OneBackend(Arc::new(backend))));
    let row = JobRow {
        id: JobId(1),
        kind: SNIPPETS_JOB.into(),
        payload: format!("{{\"account\": {}}}", folder.account.0),
        priority: 50,
        state: JobState::Running,
        attempts: 1,
        run_after: 0,
        progress_done: None,
        progress_total: None,
        last_error: None,
    };
    let writer = store.writer().clone();
    let reporter = ProgressReporter::new(
        JobId(1),
        SNIPPETS_JOB.into(),
        writer.clone(),
        Arc::new(NoJobEvents),
    );
    let ctx = JobContext {
        job_id: JobId(1),
        kind: SNIPPETS_JOB.into(),
        cancel: CancelToken::new(),
        writer,
        reporter: Arc::new(reporter),
    };
    job.run(row, ctx).await.unwrap();
    assert!(snippets(&store).await.iter().all(Option::is_some));
    assert_eq!(job.kind(), "sync.snippets");
}
