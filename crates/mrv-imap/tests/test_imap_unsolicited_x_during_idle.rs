//! Port of `TB/mailnews/imap/test/unit/test_imapUnsolicitedXDuringIdle.js`:
//! an unknown `* XFOO bar` while idling is ignored, and the `* 1 EXISTS`
//! after it still leads to the new message being fetched.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use mrv_imap::{
    AccountImapSettings, Credential, DoneMode, Endpoint, IdleEvent, IdleSession, ImapConnection,
    Login, search_all_uids, select_mailbox,
};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AuthMethod, Security, SelectMode};

const WAIT: Duration = Duration::from_secs(5);

async fn connect(server: &mrv_testkit::FakeServer) -> ImapConnection {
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
    conn
}

#[tokio::test]
async fn test_imap_unsolicited_x_during_idle() {
    let options = FakeImap::profile(Profile::ModernDovecot);
    let (hub, daemon) = (options.idle.clone(), options.daemon.clone());
    // `addMessages(…, false)`: the new message isn't announced on its own.
    hub.set_quiet(true);
    let server = options.start().await.unwrap();
    let mut conn = connect(&server).await;
    select_mailbox(&mut conn, "INBOX", &SelectMode::Plain)
        .await
        .unwrap();

    let mut session = IdleSession::start(&mut conn).await.unwrap();
    assert_eq!(hub.idling("INBOX"), 1, "INBOX connection should enter IDLE");
    let message = FakeMessage::new("Subject: new\r\n\r\nbody\r\n".to_owned());
    daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(message);
    let sent = hub.send_unsolicited("INBOX", &["* XFOO bar", "* 1 EXISTS"]);
    assert_eq!(
        sent, 1,
        "the idling connection should receive the X response"
    );

    let mut event = session.next_event(WAIT).await.unwrap();
    while event == Some(IdleEvent::Ignored) {
        event = session.next_event(WAIT).await.unwrap();
    }
    assert_eq!(event, Some(IdleEvent::Exists(1)));
    session.done(DoneMode::Normal).await.unwrap();

    // The message is fetched in response to the EXISTS.
    let uids = search_all_uids(&mut conn).await.unwrap();
    assert_eq!(uids.len(), 1, "the message should arrive");
}
