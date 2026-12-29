//! Port of `TB/mailnews/imap/test/unit/test_imapHighWater.js`: after moves
//! out of and into the folder, the highest known UID is the server's
//! highest UID, with CONDSTORE off (the plain path).
#![allow(clippy::unwrap_used)]

mod support;

use mrv_store::{get_sync_state, known_uids};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message};

#[tokio::test]
async fn the_high_water_mark_follows_the_server() {
    let messages = (1..=10).map(|n| message(n, 1)).collect();
    let mut rig = Rig::start(FakeImap::profile(Profile::Dovecot), messages).await;
    rig.sync().await.unwrap();
    // Five moved out (deleted here), five copied in (new UIDs).
    rig.on_server(|inbox| {
        inbox.remove_uids(&[1, 2, 3, 4, 5]);
        for n in 11..=15 {
            inbox.add_message(message(n, 1));
        }
    });
    rig.sync().await.unwrap();
    let folder = rig.folder.id;
    let (known, state) = rig
        .store
        .readers()
        .read(move |c| Ok((known_uids(c, folder)?, get_sync_state(c, folder)?)))
        .await
        .unwrap();
    assert_eq!(known.to_sequence_set(), "6:15");
    assert_eq!(known.max(), Some(15), "highWater == max(messageKey)");
    assert_eq!(state.unwrap().uid_next, Some(16));
    // A second round, as the original copies five more after a dummy header.
    rig.on_server(|inbox| {
        for n in 16..=20 {
            inbox.add_message(message(n, 1));
        }
        inbox.remove_uids(&[6]);
    });
    rig.sync().await.unwrap();
    let folder = rig.folder.id;
    let known = rig
        .store
        .readers()
        .read(move |c| known_uids(c, folder))
        .await
        .unwrap();
    assert_eq!(known.max(), Some(20));
    assert_eq!(known.len(), 14);
}
