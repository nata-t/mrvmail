//! Ingest against a real store: rows, counts, idempotent re-import, events.
#![allow(clippy::unwrap_used)]

use std::sync::Mutex;

use mrv_mailbox::{
    IngestBatch, IngestReport, LocationInput, MailboxEvents, PrepareContext, RawMessage,
    prepare_all,
};
use mrv_store::{AccountKind, NewAccount, NewFolder, Store, insert_account, insert_folder};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId};

#[derive(Default)]
struct Recorder {
    ingested: Mutex<Vec<Vec<MessageId>>>,
    counts: Mutex<Vec<Vec<FolderId>>>,
}

impl MailboxEvents for Recorder {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.ingested.lock().unwrap().push(ids.to_vec());
    }
    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.counts.lock().unwrap().push(folder_ids.to_vec());
    }
}

struct Fixture {
    _dir: TempDataDir,
    store: Store,
    account: AccountId,
    inbox: FolderId,
}

async fn fixture() -> Fixture {
    let dir = TempDataDir::new();
    let store = Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap();
    let (account, inbox) = store
        .writer()
        .write(|tx| {
            let local = NewAccount {
                kind: AccountKind::Local,
                display_name: "Local Folders",
                email: None,
                created_at: 0,
            };
            let account = insert_account(tx, &local)?;
            let folder = NewFolder {
                account_id: account,
                parent_id: None,
                name: "Inbox",
                flags: FolderFlags::INBOX,
                sort_order: Some(0),
            };
            Ok((account, insert_folder(tx, &folder)?))
        })
        .await
        .unwrap();
    Fixture {
        _dir: dir,
        store,
        account,
        inbox,
    }
}

fn raw(n: usize, extra_headers: &str) -> RawMessage {
    let text = format!(
        "From: \"Ann Lee\" <ann@example.invalid>\r\nTo: bob@example.invalid\r\nSubject: Re: Lunch {n}\r\n\
         Message-ID: <m{n}@example.invalid>\r\nDate: Sat, 1 Jan 2000 00:00:00 +0000\r\n{extra_headers}\r\nBody {n}\r\n"
    );
    RawMessage {
        raw: text.into_bytes(),
        fallback_date: None,
        flags: MessageFlags::empty(),
    }
}

async fn ingest(f: &Fixture, messages: &[RawMessage], events: &dyn MailboxEvents) -> IngestReport {
    let ctx = PrepareContext {
        localized_re: Vec::new(),
        received_at: 1_000,
    };
    let mut batch = IngestBatch::new(f.account);
    for prepared in prepare_all(messages, f.store.blobs(), &ctx) {
        batch.push(prepared.unwrap(), LocationInput::local(f.inbox));
    }
    batch.commit(f.store.writer(), events).await.unwrap()
}

async fn count(f: &Fixture, sql: &'static str) -> i64 {
    f.store
        .readers()
        .read(move |c| Ok(c.query_row(sql, [], |r| r.get(0))?))
        .await
        .unwrap()
}

fn three() -> Vec<RawMessage> {
    vec![
        raw(
            1,
            "X-Mozilla-Status: 0001\r\nX-Mozilla-Keys: $label1 project\r\n",
        ),
        raw(2, "References: <m1@example.invalid>\r\n"),
        raw(3, ""),
    ]
}

#[tokio::test]
async fn rows_counts_tags_and_references_land() {
    let f = fixture().await;
    let report = ingest(&f, &three(), &Recorder::default()).await;
    assert_eq!((report.ingested.len(), report.skipped), (3, 0));
    assert_eq!(count(&f, "SELECT count(*) FROM messages").await, 3);
    assert_eq!(
        count(&f, "SELECT total_count * 10 + unread_count FROM folders").await,
        32
    );
    assert_eq!(
        count(
            &f,
            "SELECT count(*) FROM messages WHERE flags & 16 = 16 AND subject_key LIKE 'Lunch %'"
        )
        .await,
        3
    );
    assert_eq!(
        count(
            &f,
            "SELECT count(*) FROM message_references WHERE ref_rfc_id = 'm1@example.invalid'"
        )
        .await,
        1
    );
    assert_eq!(count(&f, "SELECT count(*) FROM tags t JOIN message_tags mt ON mt.tag_id = t.id WHERE t.label IN ('Important', 'project')").await, 2);
    assert_eq!(
        count(
            &f,
            "SELECT count(*) FROM messages WHERE sender_name = 'Ann Lee' AND blob_hash IS NOT NULL"
        )
        .await,
        3
    );
    // Message 2 references message 1, so they share a thread rooted at 1.
    assert_eq!(count(&f, "SELECT count(*) FROM threads").await, 2);
    let pair = "SELECT count(*) FROM threads t JOIN messages m ON m.id = t.root_message_id
                WHERE t.message_count = 2 AND m.rfc_message_id = 'm1@example.invalid'";
    assert_eq!(count(&f, pair).await, 1);
    let parent = "SELECT count(*) FROM messages c JOIN messages p ON p.id = c.thread_parent_id
                  WHERE c.rfc_message_id = 'm2@example.invalid' AND p.rfc_message_id = 'm1@example.invalid'";
    assert_eq!(count(&f, parent).await, 1);
}

#[tokio::test]
async fn importing_again_adds_nothing() {
    let f = fixture().await;
    ingest(&f, &three(), &Recorder::default()).await;
    let events = Recorder::default();
    let again = ingest(&f, &three(), &events).await;
    assert_eq!((again.ingested.len(), again.skipped), (0, 3));
    assert_eq!(count(&f, "SELECT count(*) FROM messages").await, 3);
    assert!(
        events.ingested.lock().unwrap().is_empty(),
        "no event for an import that added nothing"
    );
}

#[tokio::test]
async fn a_duplicate_inside_one_batch_is_skipped() {
    let f = fixture().await;
    let report = ingest(&f, &[raw(1, ""), raw(1, "")], &Recorder::default()).await;
    assert_eq!((report.ingested.len(), report.skipped), (1, 1));
}

#[tokio::test]
async fn commit_announces_new_messages_and_counts() {
    let f = fixture().await;
    let events = Recorder::default();
    let report = ingest(&f, &three(), &events).await;
    assert_eq!(
        *events.ingested.lock().unwrap(),
        std::slice::from_ref(&report.ingested)
    );
    assert_eq!(*events.counts.lock().unwrap(), [vec![f.inbox]]);
}

#[tokio::test]
async fn a_batch_larger_than_a_chunk_lands_whole() {
    let f = fixture().await;
    let many: Vec<RawMessage> = (0..2_500).map(|n| raw(n, "")).collect();
    let report = ingest(&f, &many, &Recorder::default()).await;
    assert_eq!(report.ingested.len(), 2_500);
    assert_eq!(count(&f, "SELECT total_count FROM folders").await, 2_500);
}
