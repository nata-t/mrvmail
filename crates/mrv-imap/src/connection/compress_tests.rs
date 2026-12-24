use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName};
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::Data;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::Compress;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_types::{AuthMethod, Security};

use super::AccountImapSettings;
use crate::{Credential, Endpoint, ImapConnection, Login};

async fn logged_in(options: FakeImap) -> (FakeServer, ImapConnection) {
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
    (server, connection)
}

// Ported from test_imapCompress.js: compression on, then a 144 kB message
// streams back whole. The fake sends its first DEFLATE block with the OK.
#[tokio::test]
async fn compress_deflate_carries_a_large_message() {
    let options = FakeImap::default().extension(Compress);
    let body = "0123456789abcdef\r\n".repeat(8000);
    let raw = format!("Subject: big\r\n\r\n{body}");
    options
        .daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(FakeMessage::new(raw.clone()));
    let (server, mut connection) = logged_in(options).await;
    let info = connection
        .after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    assert!(info.compressed && connection.is_compressed());
    connection
        .execute_ok(CommandBody::select(Mailbox::Inbox).unwrap())
        .await
        .unwrap();
    let fetch = CommandBody::Fetch {
        sequence_set: "1".try_into().unwrap(),
        macro_or_item_names: MacroOrMessageDataItemNames::MessageDataItemNames(vec![
            MessageDataItemName::Rfc822,
        ]),
        uid: true,
        modifiers: vec![],
    };
    let completed = connection.execute_ok(fetch).await.unwrap();
    let Some(Data::Fetch { items, .. }) = completed.data.first() else {
        panic!("no FETCH: {completed:?}")
    };
    let text = format!("{items:?}");
    assert!(
        text.contains("0123456789abcdef"),
        "{}",
        &text[..200.min(text.len())]
    );
    assert_eq!(&server.commands()[3..], ["COMPRESS", "SELECT", "UID FETCH"]);
}

#[tokio::test]
async fn compress_waits_for_the_setting_and_the_capability() {
    let settings = AccountImapSettings {
        use_compress: false,
        ..AccountImapSettings::default()
    };
    let (_server, mut connection) = logged_in(FakeImap::default().extension(Compress)).await;
    assert!(
        !connection
            .after_authenticated(&settings)
            .await
            .unwrap()
            .compressed
    );
    let (_server, mut connection) = logged_in(FakeImap::default()).await;
    assert!(
        !connection
            .after_authenticated(&AccountImapSettings::default())
            .await
            .unwrap()
            .compressed
    );
}
