//! Plain IMAP sync (`Profile::Dovecot`, no CONDSTORE): `test_imapHighWater.js`,
//! flags re-read, expunges by UID search, and a SELECT without UIDNEXT
//! (`Fault::OmitUidNext`).
use mrv_store::get_sync_state;
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use mrv_types::MessageFlags;

use super::sync_rig::{Rig, message};
use crate::plain_sync;

fn plain<'a>(
    backend: &'a dyn crate::MailBackend,
    store: &'a std::sync::Arc<mrv_store::Store>,
    folder: &'a crate::SyncFolder,
    cx: &'a mut crate::SyncContext<'_>,
) -> futures_util::future::BoxFuture<'a, Result<crate::IncrementalReport, crate::SyncError>> {
    Box::pin(plain_sync(backend, store, folder, cx))
}

// test_imapHighWater.js: after moves in and out, the highest known UID is
// the server's highest UID, nothing more.
#[tokio::test]
async fn new_mail_arrives_and_the_high_water_mark_tracks_the_server() {
    let rig = Rig::synced(FakeImap::profile(Profile::Dovecot), 10).await;
    rig.on_server(|inbox| {
        inbox.remove_uids(&[1, 2, 3, 4, 5]);
        for n in 11..=15 {
            inbox.add_message(message(n));
        }
    });
    let report = rig.run(plain).await.unwrap();
    assert_eq!((report.added, report.vanished), (5, 5));
    assert_eq!(rig.uids().await, "6:15");
    let folder = rig.folder.id;
    let state = rig
        .store
        .readers()
        .read(move |c| get_sync_state(c, folder))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(state.uid_next, Some(16));
    assert_eq!(state.highest_modseq, None, "no CONDSTORE, no MODSEQ");
}

#[tokio::test]
async fn flags_are_read_again_and_applied_where_they_differ() {
    let rig = Rig::synced(FakeImap::profile(Profile::Dovecot), 1_200).await;
    rig.on_server(|inbox| {
        inbox.messages[0].set_flag("\\Seen");
        inbox.messages[700].set_flag("\\Flagged");
    });
    let report = rig.run(plain).await.unwrap();
    assert_eq!(report.flags_changed, 2);
    assert_eq!(rig.flags_of(1).await.0, MessageFlags::READ);
    assert_eq!(rig.flags_of(701).await.0, MessageFlags::MARKED);
    let again = rig.run(plain).await.unwrap();
    assert_eq!(again.flags_changed, 0);
}

// 9.5.2: a server that leaves [UIDNEXT] out of SELECT. The stored value
// stays, and new mail is still found through the UID search.
#[tokio::test]
async fn no_uidnext_keeps_the_stored_value_and_still_finds_new_mail() {
    let options = FakeImap::profile(Profile::Dovecot);
    let faults = options.faults.clone();
    let rig = Rig::synced(options, 3).await;
    faults.arm(Fault::OmitUidNext);
    rig.on_server(|inbox| {
        inbox.add_message(message(4));
        inbox.remove_uids(&[2]);
    });
    let report = rig.run(plain).await.unwrap();
    assert_eq!((report.added, report.vanished), (1, 1));
    assert_eq!(rig.uids().await, "1,3:4");
    let folder = rig.folder.id;
    let state = rig
        .store
        .readers()
        .read(move |c| get_sync_state(c, folder))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        state.uid_next,
        Some(4),
        "the value from before the fault was armed"
    );
}
