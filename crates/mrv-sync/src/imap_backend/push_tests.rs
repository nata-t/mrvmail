//! IDLE rounds of the IMAP backend against the fake server: a new message
//! ends one as `Changed`, a quiet one ends in `DONE` as `Timeout` and the
//! connection is kept for the next, and a server without IDLE, or one
//! that refuses it, means polling.
use std::time::Duration;

use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};

use super::super::tests::backend;
use crate::{MailBackend, PushOutcome};

async fn until_idling(hub: &mrv_testkit::fake_imap::extensions::IdleHub) {
    while hub.idling("INBOX") == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn a_new_message_ends_the_round_as_changed() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let (hub, daemon) = (options.idle.clone(), options.daemon.clone());
    let (_server, backend) = backend(options).await;
    let round = backend.wait_for_changes("INBOX", Duration::from_secs(10));
    let add = async {
        until_idling(&hub).await;
        let message = FakeMessage::new("Subject: hi\r\n\r\nbody\r\n".to_owned());
        daemon
            .lock()
            .unwrap()
            .mailbox_mut("INBOX")
            .unwrap()
            .add_message(message);
    };
    let (outcome, ()) = tokio::join!(round, add);
    let watched = PushOutcome::Changed {
        watched: true,
        elsewhere: vec![],
    };
    assert_eq!(outcome.unwrap(), watched);
}

#[tokio::test]
async fn a_quiet_round_ends_in_done_and_keeps_the_connection() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let hub = options.idle.clone();
    let (_server, backend) = backend(options).await;
    let wait = Duration::from_millis(300);
    assert_eq!(
        backend.wait_for_changes("INBOX", wait).await.unwrap(),
        PushOutcome::Timeout
    );
    assert_eq!(hub.idling("INBOX"), 0, "DONE ended the IDLE");
    let opened = backend.pool.open_count();
    assert_eq!(
        backend.wait_for_changes("INBOX", wait).await.unwrap(),
        PushOutcome::Timeout
    );
    assert_eq!(
        backend.pool.open_count(),
        opened,
        "the same connection idles again"
    );
}

#[tokio::test]
async fn a_server_without_idle_is_polled() {
    let (_server, backend) = backend(FakeImap::profile(Profile::Dovecot)).await;
    let outcome = backend
        .wait_for_changes("INBOX", Duration::from_secs(1))
        .await;
    assert_eq!(outcome.unwrap(), PushOutcome::Unsupported);
}

#[tokio::test]
async fn a_refused_idle_is_not_tried_again() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let faults = options.faults.clone();
    let (_server, backend) = backend(options).await;
    let wait = Duration::from_millis(100);
    assert_eq!(
        backend.wait_for_changes("INBOX", wait).await.unwrap(),
        PushOutcome::Timeout
    );
    faults.arm(Fault::RespondNo("IDLE is off"));
    assert_eq!(
        backend.wait_for_changes("INBOX", wait).await.unwrap(),
        PushOutcome::Unsupported
    );
    faults.clear();
    assert_eq!(
        backend.wait_for_changes("INBOX", wait).await.unwrap(),
        PushOutcome::Unsupported
    );
}
