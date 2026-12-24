//! IDLE, MOVE, UIDPLUS, CHILDREN, BINARY and the Gmail items against the
//! fake server, through a plain line client.
use std::time::Duration;

use super::{Binary, Children, Gmail, Idle, Move, UidPlus};
use crate::fake_imap::model::FakeMessage;
use crate::fake_imap::{FakeImap, SharedDaemon};
use crate::fake_server::test_client::TestClient;

const PLAIN: &str = "From: a@b\r\nSubject: hi\r\n\r\nbody\r\n";
const BASE64_PART: &str = "From: a@b\r\nContent-Type: text/plain\r\nContent-Transfer-Encoding: base64\r\n\r\naGVsbG8gd29ybGQ=\r\n";

pub(crate) async fn selected(options: FakeImap) -> (crate::FakeServer, TestClient, SharedDaemon) {
    let daemon = options.daemon.clone();
    {
        let mut daemon = daemon.lock().unwrap();
        daemon.create_mailbox("Archive").unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.add_message(FakeMessage::new(PLAIN));
        inbox.add_message(FakeMessage::new(BASE64_PART).with_flags(&["\\Seen"]));
        inbox.add_message(FakeMessage::new(PLAIN));
    }
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    client.ask("1 LOGIN user password", "1 ").await;
    client.ask("2 SELECT INBOX", "2 ").await;
    (server, client, daemon)
}

#[tokio::test]
async fn idle_reports_new_mail_and_ends_on_done() {
    let (_server, mut client, daemon) = selected(FakeImap::default().extension(Idle)).await;
    assert_eq!(client.ask("3 IDLE", "+").await, ["+ idling"]);
    daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(FakeMessage::new(PLAIN));
    let exists = tokio::time::timeout(Duration::from_secs(2), client.line())
        .await
        .unwrap();
    assert_eq!(exists, "* 4 EXISTS");
    assert_eq!(client.ask("DONE", "3 ").await, ["3 OK IDLE terminated"]);
}

#[tokio::test]
async fn move_copies_then_expunges_with_copyuid_when_uidplus_is_on() {
    let options = FakeImap::default().extension(Move).extension(UidPlus);
    let (_server, mut client, daemon) = selected(options).await;
    let reply = client.ask("3 UID MOVE 1:2 Archive", "3 ").await;
    assert_eq!(
        reply,
        [
            "* OK [COPYUID 1 1:2 1:2]",
            "* 1 EXPUNGE",
            "* 1 EXPUNGE",
            "3 OK MOVE completed"
        ]
    );
    {
        let daemon = daemon.lock().unwrap();
        assert_eq!(daemon.mailbox("INBOX").unwrap().messages.len(), 1);
        assert_eq!(daemon.mailbox("Archive").unwrap().messages.len(), 2);
    }
    let missing = client.ask("4 MOVE 1 Nowhere", "4 ").await;
    assert_eq!(missing, ["4 NO [TRYCREATE] what mailbox?"]);
}

#[tokio::test]
async fn uidplus_adds_appenduid_and_copyuid_and_expunges_by_uid() {
    let (_server, mut client, _daemon) = selected(FakeImap::default().extension(UidPlus)).await;
    client.send("3 APPEND Archive {20}").await;
    assert_eq!(client.line().await, "+ Ready for literal data");
    let reply = client.ask("Subject: x\r\n\r\nbody\r\n", "3 ").await;
    assert_eq!(reply, ["3 OK [APPENDUID 2 1] APPEND completed"]);
    let copied = client.ask("4 COPY 1:2 Archive", "4 ").await;
    assert_eq!(copied, ["4 OK [COPYUID 1 1:2 2:3] COPY completed"]);
    client.ask("5 STORE 1:3 +FLAGS (\\Deleted)", "5 ").await;
    let expunged = client.ask("6 UID EXPUNGE 2", "6 ").await;
    assert_eq!(expunged, ["* 2 EXPUNGE", "6 OK EXPUNGE completed"]);
    let rest = client.ask("7 UID FETCH 1:* (FLAGS)", "7 ").await;
    assert_eq!(rest.len(), 3, "the other two deleted messages stay");
}

#[tokio::test]
async fn children_marks_mailboxes_with_and_without_inferiors() {
    let (_server, mut client, daemon) = selected(FakeImap::default().extension(Children)).await;
    daemon
        .lock()
        .unwrap()
        .create_mailbox("Archive/2027")
        .unwrap();
    let reply = client.ask("3 LIST \"\" \"%\"", "3 ").await;
    assert!(
        reply.contains(&"* LIST (\\HasChildren) \"/\" \"Archive\"".to_owned()),
        "{reply:?}"
    );
    assert!(
        reply.contains(&"* LIST (\\HasNoChildren) \"/\" \"INBOX\"".to_owned()),
        "{reply:?}"
    );
}

#[tokio::test]
async fn binary_returns_decoded_parts_as_literal8() {
    let (_server, mut client, _daemon) = selected(FakeImap::default().extension(Binary)).await;
    let size = client.ask("3 FETCH 2 (BINARY.SIZE[1])", "3 ").await;
    assert_eq!(size[0], "* 2 FETCH (BINARY.SIZE[1] 11)");
    client.send("4 FETCH 2 (BINARY.PEEK[1])").await;
    assert_eq!(client.line().await, "* 2 FETCH (BINARY[1] ~{11}");
    assert_eq!(client.line().await, "hello world)");
    assert_eq!(client.line().await, "4 OK FETCH completed");
}

#[tokio::test]
async fn gmail_items_come_back_with_empty_labels() {
    let (_server, mut client, _daemon) = selected(FakeImap::default().extension(Gmail)).await;
    let reply = client
        .ask(
            "3 UID FETCH 1 (X-GM-MSGID X-GM-THRID X-GM-LABELS FLAGS)",
            "3 ",
        )
        .await;
    assert_eq!(
        reply,
        [
            "* 1 FETCH (UID 1 FLAGS () X-GM-MSGID 1000000001 X-GM-THRID 2000000001 X-GM-LABELS ())",
            "3 OK FETCH completed"
        ]
    );
    let store = client
        .ask("4 UID STORE 1 +X-GM-LABELS (\\Starred)", "4 ")
        .await;
    assert!(store[0].starts_with("4 NO"), "{store:?}");
}
