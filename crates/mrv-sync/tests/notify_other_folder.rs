//! NOTIFY (10.2.5): while the Inbox idles, a message added to `Work` is
//! synced from the server's `* STATUS`, without waiting for a poll; an
//! overflow or a refused NOTIFY falls back to polling.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use mrv_sync::{MailBackend, PushOutcome};
use mrv_testkit::fake_imap::extensions::Notify;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message, supervise, until, until_idling};

fn options(notify: Notify) -> FakeImap {
    let options = FakeImap::profile(Profile::ModernDovecot).extension(notify);
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Work")
        .unwrap()
        .subscribed = true;
    options
}

#[tokio::test]
async fn notify_other_folder_syncs_without_a_poll() {
    let options = options(Notify::default());
    let hub = options.idle.clone();
    let rig = Rig::start(options, vec![message(1, 1)]).await;
    let (_events, mut ingested, _handle) = supervise(&rig);
    tokio::time::timeout(Duration::from_secs(10), ingested.recv())
        .await
        .unwrap();
    until_idling(&hub).await;
    until(|| rig.backend.push_covers_other_folders()).await;

    {
        let mut daemon = rig.daemon.lock().unwrap();
        daemon
            .mailbox_mut("Work")
            .unwrap()
            .add_message(message(2, 1));
    }
    let ids = tokio::time::timeout(Duration::from_secs(3), ingested.recv())
        .await
        .expect("the Work message is synced from NOTIFY within 3 s")
        .unwrap();
    assert_eq!(ids.len(), 1);
}

#[tokio::test]
async fn notify_overflow_turns_it_off_for_the_connection() {
    let options = options(Notify::default());
    let hub = options.idle.clone();
    let rig = Rig::start(options, vec![message(1, 1)]).await;
    let (_events, _ingested, _handle) = supervise(&rig);
    until_idling(&hub).await;
    until(|| rig.backend.push_covers_other_folders()).await;
    let overflow = ["* OK [NOTIFICATIONOVERFLOW] too many events"];
    assert_eq!(hub.send_unsolicited("INBOX", &overflow), 1);
    until(|| !rig.backend.push_covers_other_folders()).await;
    until_idling(&hub).await;
}

#[tokio::test]
async fn a_refused_notify_still_idles_on_the_inbox() {
    let options = options(Notify {
        refuse: true,
        ..Notify::default()
    });
    let hub = options.idle.clone();
    let rig = Rig::start(options, vec![message(1, 1)]).await;
    let (_events, mut ingested, _handle) = supervise(&rig);
    tokio::time::timeout(Duration::from_secs(10), ingested.recv())
        .await
        .unwrap();
    until_idling(&hub).await;
    assert!(!rig.backend.push_covers_other_folders());
    rig.on_server(|inbox| {
        inbox.add_message(message(2, 1));
    });
    tokio::time::timeout(Duration::from_secs(3), ingested.recv())
        .await
        .expect("IDLE still brings Inbox mail")
        .unwrap();
}

// Dovecot puts the selected mailbox's held-back `* n EXISTS` in the reply to
// NOTIFY SET; a round that dropped it would IDLE past mail already there.
#[tokio::test]
async fn new_mail_in_the_notify_reply_ends_the_round_at_once() {
    let options = options(Notify {
        report_selected: true,
        ..Notify::default()
    });
    let rig = Rig::start(options, vec![message(1, 1)]).await;
    let round = rig
        .backend
        .wait_for_changes("INBOX", Duration::from_secs(30));
    let outcome = tokio::time::timeout(Duration::from_secs(3), round)
        .await
        .expect("the round ends without waiting in IDLE")
        .unwrap();
    assert!(
        matches!(outcome, PushOutcome::Changed { watched: true, .. }),
        "{outcome:?}"
    );
}
