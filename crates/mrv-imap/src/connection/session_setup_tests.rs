use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::{Advertise, Enable, Id};
use mrv_types::{AuthMethod, Security};

use super::{AccountImapSettings, SessionInfo};
use crate::{Credential, Endpoint, ImapConnection, Login};

const GMAIL_ID: &str = "(\"name\" \"GImap\" \"vendor\" \"Google, Inc.\" \"support-url\" \"http://mail.google.com/support\")";

async fn set_up(options: FakeImap, settings: AccountImapSettings) -> (FakeServer, SessionInfo) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut connection = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    connection.authenticate(&login).await.unwrap();
    let info = connection.after_authenticated(&settings).await.unwrap();
    (server, info)
}

/// The commands after the login (CAPABILITY, AUTHENTICATE, CAPABILITY).
fn after_login(server: &FakeServer) -> Vec<String> {
    server.commands()[3..].to_vec()
}

// Ported from test_imapID.js: our ID goes out, the server's is kept as sent.
#[tokio::test]
async fn id_is_sent_and_the_server_id_kept_as_written() {
    let id = Id::new(GMAIL_ID);
    let client_id = id.client_id();
    let (server, info) = set_up(
        FakeImap::default().extension(id),
        AccountImapSettings::default(),
    )
    .await;
    assert_eq!(after_login(&server), ["ID"]);
    assert_eq!(info.server_id.as_deref(), Some(GMAIL_ID));
    let expected = format!(
        "(\"name\" \"mrvmail\" \"version\" \"{}\")",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        client_id.lock().unwrap().as_deref(),
        Some(expected.as_str())
    );
}

// Ported from test_imapIDNoParenGroup.js: `* ID ` with nothing after it.
#[tokio::test]
async fn an_id_reply_with_nothing_in_it_is_no_server_id() {
    for response in ["", "NIL"] {
        let (_server, info) = set_up(
            FakeImap::default().extension(Id::new(response)),
            AccountImapSettings::default(),
        )
        .await;
        assert_eq!(info.server_id, None, "{response:?}");
    }
}

fn modern() -> FakeImap {
    FakeImap::default()
        .extension(Enable)
        .extension(Advertise::names(&["CONDSTORE", "QRESYNC", "UTF8=ACCEPT"]))
        .extension(Id::new("NIL"))
}

#[tokio::test]
async fn enable_asks_for_what_is_announced_before_id() {
    let options = modern();
    let transcript = options.transcript.clone();
    let (server, info) = set_up(options, AccountImapSettings::default()).await;
    assert_eq!(after_login(&server), ["ENABLE", "ID"]);
    assert!(
        transcript
            .lines()
            .iter()
            .any(|l| l.ends_with(" ENABLE QRESYNC CONDSTORE UTF8=ACCEPT"))
    );
    assert_eq!(info.enabled, ["QRESYNC", "CONDSTORE", "UTF8=ACCEPT"]);
}

#[tokio::test]
async fn use_condstore_off_leaves_condstore_and_qresync_alone() {
    let settings = AccountImapSettings {
        use_condstore: false,
        ..AccountImapSettings::default()
    };
    let (_server, info) = set_up(modern(), settings).await;
    assert_eq!(info.enabled, ["UTF8=ACCEPT"]);
}

#[tokio::test]
async fn a_server_without_extensions_gets_no_setup_commands() {
    let (server, info) = set_up(FakeImap::default(), AccountImapSettings::default()).await;
    assert_eq!(after_login(&server), Vec::<String>::new());
    assert!(info.namespaces.is_none() && info.server_id.is_none() && info.enabled.is_empty());
}
