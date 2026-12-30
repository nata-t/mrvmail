//! NOTIFY SET against the fake server: the changes its reply carries.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::Notify;
use mrv_types::Security;

use super::{NotifySpec, notify_set};
use crate::{Endpoint, IdleEvent, ImapConnection};

async fn selected_inbox(notify: Notify) -> (mrv_testkit::FakeServer, ImapConnection) {
    let server = FakeImap::default().extension(notify).start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    conn.execute_ok(CommandBody::login("user", "password").unwrap())
        .await
        .unwrap();
    let select = CommandBody::Select {
        mailbox: Mailbox::Inbox,
        parameters: vec![],
    };
    conn.execute_ok(select).await.unwrap();
    (server, conn)
}

#[tokio::test]
async fn notify_set_hands_back_the_exists_in_its_reply() {
    let notify = Notify {
        report_selected: true,
        ..Notify::default()
    };
    let (_server, mut conn) = selected_inbox(notify).await;
    let events = notify_set(&mut conn, &NotifySpec::default()).await.unwrap();
    assert!(
        matches!(events.as_slice(), [IdleEvent::Exists(_)]),
        "{events:?}"
    );
}

#[tokio::test]
async fn notify_set_with_a_bare_ok_has_no_events() {
    let (_server, mut conn) = selected_inbox(Notify::default()).await;
    let events = notify_set(&mut conn, &NotifySpec::default()).await.unwrap();
    assert_eq!(events, Vec::new());
}
