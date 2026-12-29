//! New mail through IDLE (10.1.6): the supervisor starts its IDLE loop on
//! the Inbox, the server gets a message, and its ingest is announced
//! within 3 s, without waiting for the 10-minute poll.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::ConnectionState;
use support::{Rig, message, supervise, until_idling};

#[tokio::test]
async fn idle_new_mail_is_ingested_within_3_s() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let hub = options.idle.clone();
    let rig = Rig::start(options, vec![message(1, 2)]).await;
    let (events, mut ingested, _handle) = supervise(&rig);

    // The first pass ingests message 1, then the Inbox connection idles.
    tokio::time::timeout(Duration::from_secs(10), ingested.recv())
        .await
        .unwrap();
    until_idling(&hub).await;
    assert!(
        events
            .states
            .lock()
            .unwrap()
            .contains(&ConnectionState::Idle)
    );

    rig.on_server(|inbox| {
        inbox.add_message(message(2, 2));
    });
    let started = tokio::time::Instant::now();
    let ids = tokio::time::timeout(Duration::from_secs(3), ingested.recv())
        .await
        .expect("the new message is ingested within 3 s")
        .unwrap();
    assert_eq!(ids.len(), 1);
    println!("ingested {:?} after the append", started.elapsed());
}
