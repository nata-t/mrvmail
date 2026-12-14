//! Ingest threads messages as they arrive: the threads fixture comes out with
//! the thread count and grouping in its manifest, and a full rebuild with
//! batch JWZ agrees.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mrv_mailbox::{
    IngestBatch, LocationInput, MailboxService, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_store::{AccountKind, NewAccount, NewFolder, Store, insert_account, insert_folder};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, FolderFlags, FolderId};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mrv-testkit/fixtures/threads")
}

#[derive(serde::Deserialize)]
struct Manifest {
    messages: usize,
    threads: usize,
    groups: Vec<Vec<String>>,
}

fn manifest() -> Manifest {
    serde_json::from_str(&std::fs::read_to_string(fixture_dir().join("manifest.json")).unwrap())
        .unwrap()
}

/// The fixture's messages in file-name order, which puts replies first.
fn fixture_messages() -> Vec<RawMessage> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(fixture_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "eml"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| RawMessage::from(std::fs::read(p).unwrap()))
        .collect()
}

/// Groups as sets of short IDs (`a1` for `<a1@threads.invalid>`).
async fn groups(store: &Store, account: AccountId) -> BTreeSet<BTreeSet<String>> {
    let rows: Vec<(i64, String)> = store
        .readers()
        .read(move |c| {
            let mut stmt =
                c.prepare("SELECT thread_id, rfc_message_id FROM messages WHERE account_id = ?1")?;
            let rows = stmt.query_map([account.0], |r| Ok((r.get(0)?, r.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .await
        .unwrap();
    let mut by_thread: BTreeMap<i64, BTreeSet<String>> = BTreeMap::new();
    for (thread, id) in rows {
        let short = id.split('@').next().unwrap().to_owned();
        by_thread.entry(thread).or_default().insert(short);
    }
    by_thread.into_values().collect()
}

async fn thread_rows(store: &Store) -> i64 {
    store
        .readers()
        .read(|c| Ok(c.query_row("SELECT count(*) FROM threads", [], |r| r.get(0))?))
        .await
        .unwrap()
}

/// A store with a Local Folders account and an Inbox.
async fn local_inbox() -> (TempDataDir, Arc<Store>, AccountId, FolderId) {
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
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
    (dir, store, account, inbox)
}

#[tokio::test]
async fn ingest_threads_matches_the_fixture_manifest() {
    let (_dir, store, account, inbox) = local_inbox().await;
    let mut batch = IngestBatch::new(account);
    let ctx = PrepareContext {
        localized_re: Vec::new(),
        received_at: 0,
    };
    for prepared in prepare_all(&fixture_messages(), store.blobs(), &ctx) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    let report = batch.commit(store.writer(), &NoEvents).await.unwrap();

    let expected = manifest();
    let want: BTreeSet<BTreeSet<String>> = expected
        .groups
        .iter()
        .map(|g| g.iter().cloned().collect())
        .collect();
    let thread_count = i64::try_from(expected.threads).unwrap();
    assert_eq!(report.ingested.len(), expected.messages);
    assert_eq!(thread_rows(&store).await, thread_count);
    assert_eq!(groups(&store, account).await, want);

    let mailbox = MailboxService::new(Arc::clone(&store), Arc::new(NoEvents));
    let rebuilt = mailbox.rebuild_threads(account).await.unwrap();
    assert_eq!(
        (rebuilt.messages, rebuilt.threads),
        (expected.messages, expected.threads)
    );
    assert_eq!(groups(&store, account).await, want);
    assert_eq!(thread_rows(&store).await, thread_count);
}
