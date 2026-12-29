//! QRESYNC sync against the fake server: no change, flags, expunge, new
//! mail, all at once, and a UIDVALIDITY change.
use mrv_store::get_sync_state;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::MessageFlags;

use super::sync_rig::{Rig, message};
use crate::qresync_sync;

fn qresync<'a>(
    backend: &'a dyn crate::MailBackend,
    store: &'a std::sync::Arc<mrv_store::Store>,
    folder: &'a crate::SyncFolder,
    cx: &'a mut crate::SyncContext<'_>,
) -> futures_util::future::BoxFuture<'a, Result<crate::IncrementalReport, crate::SyncError>> {
    Box::pin(qresync_sync(backend, store, folder, cx))
}

async fn synced(count: u32) -> Rig {
    Rig::synced(FakeImap::profile(Profile::ModernDovecot), count).await
}

#[tokio::test]
async fn nothing_changed_writes_nothing_but_the_sync_time() {
    let rig = synced(6).await;
    let before = rig.message_count().await;
    let report = rig.run(qresync).await.unwrap();
    assert_eq!(
        (report.vanished, report.flags_changed, report.added),
        (0, 0, 0)
    );
    assert_eq!(report.uid_validity_changed, None);
    assert_eq!(rig.message_count().await, before);
    let folder = rig.folder.id;
    let state = rig
        .store
        .readers()
        .read(move |c| get_sync_state(c, folder))
        .await
        .unwrap()
        .unwrap();
    assert!(state.last_sync_at.is_some());
}

// test_imapFlagChange.js on the QRESYNC path: a flag set elsewhere, a
// keyword added and removed, each visible after one sync.
#[tokio::test]
async fn flag_and_keyword_changes_come_through() {
    let rig = synced(6).await;
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let third = inbox.messages.iter_mut().find(|m| m.uid == 3).unwrap();
        third.set_flag("\\Seen");
        third.set_flag("$Forwarded");
        third.set_flag("randomtag");
        third.modseq = modseq;
    });
    let report = rig.run(qresync).await.unwrap();
    assert_eq!(report.flags_changed, 1);
    let (flags, tags) = rig.flags_of(3).await;
    assert_eq!(flags, MessageFlags::READ | MessageFlags::FORWARDED);
    assert_eq!(tags, vec!["randomtag"]);
    rig.on_server(|inbox| {
        let modseq = inbox.bump_modseq();
        let third = inbox.messages.iter_mut().find(|m| m.uid == 3).unwrap();
        third.clear_flag("randomtag");
        third.clear_flag("\\Seen");
        third.modseq = modseq;
    });
    rig.run(qresync).await.unwrap();
    let (flags, tags) = rig.flags_of(3).await;
    assert_eq!(flags, MessageFlags::FORWARDED);
    assert_eq!(tags, Vec::<String>::new());
}

// test_syncChanges.js: messages expunged elsewhere disappear here.
#[tokio::test]
async fn expunged_messages_are_removed() {
    let rig = synced(6).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[2, 5]);
    });
    let report = rig.run(qresync).await.unwrap();
    assert_eq!(report.vanished, 2);
    assert_eq!(rig.uids().await, "1,3:4,6");
    assert_eq!(rig.message_count().await, 4);
}

#[tokio::test]
async fn new_mail_and_every_change_at_once() {
    let rig = synced(6).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[1]);
        let modseq = inbox.bump_modseq();
        let sixth = inbox.messages.iter_mut().find(|m| m.uid == 6).unwrap();
        sixth.set_flag("\\Flagged");
        sixth.modseq = modseq;
        inbox.add_message(message(7));
        inbox.add_message(message(8));
    });
    let report = rig.run(qresync).await.unwrap();
    assert_eq!(
        (report.vanished, report.flags_changed, report.added),
        (1, 1, 2)
    );
    assert_eq!(rig.uids().await, "2:8");
    assert_eq!(rig.flags_of(6).await.0, MessageFlags::MARKED);
    assert_eq!(rig.message_count().await, 7);
    let again = rig.run(qresync).await.unwrap();
    assert_eq!(
        (again.vanished, again.flags_changed, again.added),
        (0, 0, 0)
    );
}

#[tokio::test]
async fn a_new_uidvalidity_is_reported_and_nothing_is_touched() {
    let rig = synced(3).await;
    rig.on_server(|inbox| {
        inbox.uid_validity += 1;
        inbox.remove_uids(&[1]);
    });
    let report = rig.run(qresync).await.unwrap();
    assert!(report.uid_validity_changed.is_some());
    assert_eq!(rig.uids().await, "1:3", "the reset (9.6) does the rest");
}
