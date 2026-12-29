//! The server recreates the mailbox: same messages, new UIDVALIDITY and
//! UIDs. After the reset and a new initial sync there are no duplicates
//! and the threads are intact (`HandleUidInvalidation`).
use mrv_mailbox::PrepareContext;
use mrv_store::get_sync_state;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};

use super::sync_rig::Rig;
use crate::{AdaptiveSize, SyncContext, initial_sync, qresync_sync, reset_folder};

fn threaded(n: u32, parent: Option<u32>) -> FakeMessage {
    let reply = parent.map_or_default(|p| format!("In-Reply-To: <m{p}@example.org>\r\n"));
    FakeMessage::new(format!(
        "From: a@example.org\r\nSubject: Topic\r\nMessage-ID: <m{n}@example.org>\r\n{reply}\r\nbody {n}\r\n"
    ))
}

async fn counts(rig: &Rig) -> (i64, i64, i64) {
    rig.store
        .readers()
        .read(|c| {
            let messages = c.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?;
            let threads = c.query_row("SELECT count(*) FROM threads", [], |r| r.get(0))?;
            let biggest = c.query_row(
                "SELECT coalesce(max(message_count), 0) FROM threads",
                [],
                |r| r.get(0),
            )?;
            Ok((messages, threads, biggest))
        })
        .await
        .unwrap()
}

fn qresync<'a>(
    backend: &'a dyn crate::MailBackend,
    store: &'a std::sync::Arc<mrv_store::Store>,
    folder: &'a crate::SyncFolder,
    cx: &'a mut SyncContext<'_>,
) -> futures_util::future::BoxFuture<'a, Result<crate::IncrementalReport, crate::SyncError>> {
    Box::pin(qresync_sync(backend, store, folder, cx))
}

/// Four messages in two threads, synced once.
async fn threaded_rig() -> Rig {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.add_message(threaded(1, None));
        inbox.add_message(threaded(2, Some(1)));
        inbox.add_message(threaded(3, Some(2)));
        inbox.add_message(threaded(4, None));
    }
    Rig::synced(options, 0).await
}

/// `doveadm mailbox delete` then `create`: a new validity, UIDs from 101.
fn recreate_on_server(rig: &Rig) {
    rig.on_server(|inbox| {
        inbox.uid_validity += 1;
        for (index, message) in inbox.messages.iter_mut().enumerate() {
            message.uid = 101 + u32::try_from(index).unwrap();
        }
        inbox.uid_next = 105;
    });
}

async fn refill(rig: &Rig) {
    let prepare = PrepareContext::default();
    let mut sizes = AdaptiveSize::headers();
    let mut cx = SyncContext {
        events: &rig.events,
        prepare: &prepare,
        sizes: &mut sizes,
    };
    initial_sync(rig.backend.as_ref(), &rig.store, &rig.folder, &mut cx)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_recreated_mailbox_refills_without_duplicates_and_keeps_threads() {
    let rig = threaded_rig().await;
    let before = counts(&rig).await;
    assert_eq!(before, (4, 2, 3));
    recreate_on_server(&rig);
    let new_validity = rig
        .run(qresync)
        .await
        .unwrap()
        .uid_validity_changed
        .unwrap();

    let reset = reset_folder(&rig.store, rig.folder.id, new_validity, &rig.events)
        .await
        .unwrap();
    assert_eq!((reset.unlinked, reset.deleted), (4, 4));
    assert_eq!(counts(&rig).await, (0, 0, 0));
    let folder = rig.folder.id;
    let state = rig
        .store
        .readers()
        .read(move |c| get_sync_state(c, folder))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(state.uid_validity, Some(new_validity));
    assert_eq!(
        (state.uid_next, state.highest_modseq, state.last_sync_at),
        (None, None, None)
    );

    refill(&rig).await;
    assert_eq!(counts(&rig).await, before, "same messages, same threads");
    assert_eq!(rig.uids().await, "101:104");
    let again = rig.run(qresync).await.unwrap();
    assert_eq!(again.uid_validity_changed, None);
}
