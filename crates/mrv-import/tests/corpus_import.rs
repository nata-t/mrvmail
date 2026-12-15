//! The benchmark corpus imports cleanly: every message is read, and threading
//! rebuilds exactly the threads the generator planned.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_import::{ImportSource, NoProgress, import};
use mrv_mailbox::{MailboxService, NoEvents};
use mrv_store::Store;
use mrv_testkit::TempDataDir;
use mrv_testkit::corpus::{CorpusSpec, generate_corpus};
use mrv_types::CancelToken;

#[tokio::test(flavor = "multi_thread")]
async fn a_generated_corpus_imports_with_its_planned_threads() {
    let dir = TempDataDir::new();
    let out = dir.path().join("corpus");
    let spec = CorpusSpec {
        messages: 1_000,
        folders: 4,
        inbox: 400,
        seed: 42,
    };
    let manifest = generate_corpus(&spec, &out).unwrap();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let mailbox = MailboxService::new(Arc::clone(&store), Arc::new(NoEvents));
    for folder in &manifest.folders {
        let source = ImportSource::Mbox(out.join(&folder.file));
        let report = import(&mailbox, &source, &NoProgress, &CancelToken::new())
            .await
            .unwrap();
        assert_eq!(
            report.imported,
            u64::from(folder.messages),
            "{}",
            folder.name
        );
    }
    let (messages, threads, named): (u32, u32, u32) = store
        .readers()
        .read(|c| {
            Ok(c.query_row(
                "SELECT count(*), count(DISTINCT thread_id), count(sender_name) FROM messages",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?)
        })
        .await
        .unwrap();
    assert_eq!(messages, 1_000);
    assert_eq!(
        threads, manifest.threads,
        "threading found the planned threads"
    );
    assert_eq!(named, 1_000, "every sender has a name");
}
