//! IDLE against the fake server (`Profile::ModernDovecot`): the `+`, data
//! before it, a refusal, the events while idling and data after `DONE`.
use std::time::Duration;

use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use mrv_types::{AuthMethod, Security, SelectMode, UidSet};

use super::*;
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, ImapError, Login};

const WAIT: Duration = Duration::from_secs(5);

async fn idling_ready(options: FakeImap) -> (mrv_testkit::FakeServer, ImapConnection) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    conn.authenticate(&login).await.unwrap();
    conn.after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    crate::select_mailbox(&mut conn, "INBOX", &SelectMode::Plain)
        .await
        .unwrap();
    (server, conn)
}

#[tokio::test]
async fn idle_start_waits_for_the_continuation_and_done_ends_it() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let hub = options.idle.clone();
    let (_server, mut conn) = idling_ready(options).await;
    let mut session = IdleSession::start(&mut conn).await.unwrap();
    assert_eq!(hub.idling("INBOX"), 1);
    assert_eq!(
        session
            .next_event(Duration::from_millis(200))
            .await
            .unwrap(),
        None
    );
    assert_eq!(session.done(DoneMode::Normal).await.unwrap(), vec![]);
    let uids = crate::search_all_uids(&mut conn).await.unwrap();
    assert!(uids.is_empty(), "the connection works after DONE");
}

#[tokio::test]
async fn idle_start_keeps_data_sent_before_the_continuation() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    options
        .idle
        .before_continuation(&["* 2 EXISTS", "* 1 RECENT"]);
    let (_server, mut conn) = idling_ready(options).await;
    let mut session = IdleSession::start(&mut conn).await.unwrap();
    assert_eq!(
        session.next_event(WAIT).await.unwrap(),
        Some(IdleEvent::Exists(2))
    );
    assert_eq!(
        session.next_event(WAIT).await.unwrap(),
        Some(IdleEvent::Ignored)
    );
}

#[tokio::test]
async fn idle_start_rejected_with_no_or_bad_leaves_the_connection_usable() {
    for fault in [
        Fault::RespondNo("IDLE disabled"),
        Fault::RespondBad("no IDLE here"),
    ] {
        let options = FakeImap::profile(Profile::ModernDovecot);
        let faults = options.faults.clone();
        let (_server, mut conn) = idling_ready(options).await;
        faults.arm(fault);
        let error = IdleSession::start(&mut conn).await.err().unwrap();
        assert!(matches!(error, ImapError::IdleRejected { .. }), "{error:?}");
        crate::search_all_uids(&mut conn).await.unwrap();
    }
}

#[tokio::test]
async fn idle_events_cover_exists_expunge_fetch_vanished_and_bye() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let (hub, daemon) = (options.idle.clone(), options.daemon.clone());
    let (_server, mut conn) = idling_ready(options).await;
    let mut session = IdleSession::start(&mut conn).await.unwrap();
    daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(FakeMessage::new("Subject: a\r\n\r\nbody\r\n".to_owned()));
    assert_eq!(
        session.next_event(WAIT).await.unwrap(),
        Some(IdleEvent::Exists(1))
    );
    let lines = [
        "* 3 EXPUNGE",
        "* 4 FETCH (FLAGS (\\Seen))",
        "* VANISHED 5:6",
        "* OK Still here",
    ];
    assert_eq!(hub.send_unsolicited("INBOX", &lines), 1);
    let mut seen = Vec::new();
    for _ in 0..lines.len() {
        seen.push(session.next_event(WAIT).await.unwrap().unwrap());
    }
    let vanished = IdleEvent::Vanished(UidSet::range(5, 6));
    let want = [
        IdleEvent::Expunge(3),
        IdleEvent::Fetch(4),
        vanished,
        IdleEvent::Ignored,
    ];
    assert_eq!(seen, want);
    assert_eq!(hub.send_unsolicited("INBOX", &["* BYE going away"]), 1);
    assert!(matches!(
        session.next_event(WAIT).await,
        Err(ImapError::Bye)
    ));
}

#[tokio::test]
async fn idle_done_returns_data_sent_after_done() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    options.idle.after_done(&["* 7 EXISTS"]);
    let (_server, mut conn) = idling_ready(options).await;
    let session = IdleSession::start(&mut conn).await.unwrap();
    let events = session.done(DoneMode::Normal).await.unwrap();
    assert_eq!(events, vec![IdleEvent::Exists(7)]);
}

#[tokio::test]
async fn idle_done_also_returns_events_not_handed_out() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    options.idle.before_continuation(&["* 3 EXISTS"]);
    let (_server, mut conn) = idling_ready(options).await;
    let session = IdleSession::start(&mut conn).await.unwrap();
    assert_eq!(
        session.done(DoneMode::Shutdown).await.unwrap(),
        vec![IdleEvent::Exists(3)]
    );
}

#[test]
fn idle_done_waits_30_s_normally_and_5_s_on_shutdown() {
    assert_eq!(DoneMode::Normal.wait(), Duration::from_secs(30));
    assert_eq!(DoneMode::Shutdown.wait(), Duration::from_secs(5));
}
