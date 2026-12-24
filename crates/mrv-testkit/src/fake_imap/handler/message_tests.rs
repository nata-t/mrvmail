use jiff::Timestamp;

use crate::fake_imap::model::FakeMessage;
use crate::fake_imap::{FakeImap, SharedDaemon};
use crate::fake_server::test_client::TestClient;

const FIRST: &str = "Subject: Hello\r\nFrom: ann@mrv.test\r\n\r\nfirst body\r\n";
const SECOND: &str = "Subject: Second\r\n\r\nsecond\r\n";

/// Logged in with INBOX selected: UID 1 (read, 2026-01-02) and UID 2
/// (unread, 2026-03-04), and an empty `Work`.
async fn selected(command: &str) -> (crate::FakeServer, TestClient, SharedDaemon) {
    let options = FakeImap::default();
    let daemon = options.daemon.clone();
    {
        let mut account = daemon.lock().unwrap();
        account.create_mailbox("Work").unwrap();
        let inbox = account.mailbox_mut("INBOX").unwrap();
        let date = |text: &str| text.parse::<Timestamp>().unwrap();
        inbox.add_message(
            FakeMessage::new(FIRST)
                .with_flags(&["\\Seen"])
                .with_internal_date(date("2026-01-02T10:00:00Z")),
        );
        inbox
            .add_message(FakeMessage::new(SECOND).with_internal_date(date("2026-03-04T10:00:00Z")));
    }
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    client.ask("0 LOGIN user password", "0 ").await;
    client.ask(&format!("0 {command} INBOX"), "0 ").await;
    (server, client, daemon)
}

#[tokio::test]
async fn fetch_reports_the_requested_items() {
    let (_server, mut client, _daemon) = selected("SELECT").await;
    assert_eq!(
        client
            .ask("1 FETCH 1:* (UID FLAGS RFC822.SIZE INTERNALDATE)", "1 ")
            .await,
        [
            "* 1 FETCH (UID 1 FLAGS (\\Seen) RFC822.SIZE 50 INTERNALDATE \"02-Jan-2026 10:00:00 +0000\")",
            "* 2 FETCH (UID 2 FLAGS () RFC822.SIZE 27 INTERNALDATE \"04-Mar-2026 10:00:00 +0000\")",
            "1 OK FETCH completed",
        ]
    );
}

#[tokio::test]
async fn body_sections_come_back_as_literals() {
    let (_server, mut client, _daemon) = selected("SELECT").await;
    // The test client stops at the literal's blank line; read on by hand.
    assert_eq!(
        client
            .ask("1 FETCH 1 (BODY.PEEK[HEADER.FIELDS (SUBJECT)])", "1 ")
            .await,
        [
            "* 1 FETCH (BODY[HEADER.FIELDS (SUBJECT)] {18}",
            "Subject: Hello",
            ""
        ]
    );
    assert_eq!(
        [client.line().await, client.line().await],
        [")", "1 OK FETCH completed"]
    );
    assert_eq!(
        client.ask("2 FETCH 2 (BODY.PEEK[TEXT]<0.3>)", "2 ").await,
        [
            "* 2 FETCH (BODY[TEXT]<0> {3}",
            "sec)",
            "2 OK FETCH completed"
        ]
    );
}

#[tokio::test]
async fn a_body_fetch_sets_seen_unless_examined() {
    let (_server, mut client, daemon) = selected("EXAMINE").await;
    client.ask("1 FETCH 2 (BODY[])", "1 ").await;
    assert!(!daemon.lock().unwrap().mailbox("INBOX").unwrap().messages[1].has_flag("\\Seen"));
    client.ask("2 SELECT INBOX", "2 ").await;
    let reply = client.ask("3 FETCH 2 (BODY[TEXT])", "3 ").await;
    assert_eq!(reply[0], "* 2 FETCH (BODY[TEXT] {8}");
    assert_eq!(reply[2], " FLAGS (\\Seen))");
}

#[tokio::test]
async fn uid_commands_report_uids_and_take_huge_ranges() {
    let (server, mut client, _daemon) = selected("SELECT").await;
    assert_eq!(
        client.ask("1 UID FETCH 2:4294967295 (FLAGS)", "1 ").await,
        ["* 2 FETCH (UID 2 FLAGS ())", "1 OK FETCH completed"]
    );
    assert_eq!(
        client.ask("2 UID SEARCH UNSEEN", "2 ").await,
        ["* SEARCH 2", "2 OK SEARCH completed"]
    );
    assert!(server.commands().contains(&"UID FETCH".to_owned()));
}

#[tokio::test]
async fn store_changes_flags_and_answers_unless_silent() {
    let (_server, mut client, daemon) = selected("SELECT").await;
    assert_eq!(
        client.ask("1 STORE 1:2 +FLAGS (\\Flagged)", "1 ").await,
        [
            "* 1 FETCH (FLAGS (\\Seen \\Flagged))",
            "* 2 FETCH (FLAGS (\\Flagged))",
            "1 OK STORE completed"
        ]
    );
    assert_eq!(
        client
            .ask("2 UID STORE 1 -FLAGS.SILENT (\\Seen)", "2 ")
            .await,
        ["2 OK STORE completed"]
    );
    let modseq = daemon.lock().unwrap().mailbox("INBOX").unwrap().messages[0].modseq;
    client.ask("3 STORE 1 FLAGS (\\Flagged)", "3 ").await;
    assert_eq!(
        daemon.lock().unwrap().mailbox("INBOX").unwrap().messages[0].modseq,
        modseq
    );
}

#[tokio::test]
async fn an_examined_mailbox_refuses_changes() {
    let (_server, mut client, _daemon) = selected("EXAMINE").await;
    assert_eq!(
        client.ask("1 STORE 1 +FLAGS (\\Deleted)", "1 ").await,
        ["1 NO mailbox is read-only"]
    );
    assert_eq!(
        client.ask("2 EXPUNGE", "2 ").await,
        ["2 NO mailbox is read-only"]
    );
}

#[tokio::test]
async fn expunge_close_and_unselect() {
    let (_server, mut client, daemon) = selected("SELECT").await;
    client
        .ask("1 STORE 1:2 +FLAGS.SILENT (\\Deleted)", "1 ")
        .await;
    assert_eq!(
        client.ask("2 UNSELECT", "2 ").await,
        ["2 OK UNSELECT completed"]
    );
    assert_eq!(
        daemon
            .lock()
            .unwrap()
            .mailbox("INBOX")
            .unwrap()
            .messages
            .len(),
        2
    );
    client.ask("3 SELECT INBOX", "3 ").await;
    client
        .ask("4 STORE 2 -FLAGS.SILENT (\\Deleted)", "4 ")
        .await;
    assert_eq!(
        client.ask("5 EXPUNGE", "5 ").await,
        ["* 1 EXPUNGE", "5 OK EXPUNGE completed"]
    );
    client
        .ask("6 STORE 1 +FLAGS.SILENT (\\Deleted)", "6 ")
        .await;
    client.ask("7 CLOSE", "7 ").await;
    assert_eq!(
        daemon
            .lock()
            .unwrap()
            .mailbox("INBOX")
            .unwrap()
            .messages
            .len(),
        0
    );
}

#[tokio::test]
async fn append_adds_a_message_and_tells_the_selected_mailbox() {
    let (_server, mut client, daemon) = selected("SELECT").await;
    assert_eq!(
        client.ask("1 APPEND INBOX (\\Seen) {9}", "+").await,
        ["+ Ready for literal data"]
    );
    // The literal's 9 bytes, then the CRLF that ends the command.
    assert_eq!(
        client.ask("Subject: ", "1 ").await,
        ["* 3 EXISTS", "1 OK APPEND completed"]
    );
    client
        .send("2 APPEND Work \"04-Mar-2026 10:00:00 +0000\" {2+}")
        .await;
    assert_eq!(client.ask("hi", "2 ").await, ["2 OK APPEND completed"]);
    {
        let account = daemon.lock().unwrap();
        assert!(account.mailbox("INBOX").unwrap().messages[2].has_flag("\\Seen"));
        let work = &account.mailbox("Work").unwrap().messages[0];
        assert_eq!(
            work.internal_date,
            "2026-03-04T10:00:00Z".parse::<Timestamp>().unwrap()
        );
    }
    client.send("3 APPEND Nope {1+}").await;
    assert_eq!(
        client.ask("x", "3 ").await,
        ["3 NO [TRYCREATE] no such mailbox"]
    );
}

#[tokio::test]
async fn copy_gives_new_uids_in_the_target() {
    let (_server, mut client, daemon) = selected("SELECT").await;
    assert_eq!(
        client.ask("1 UID COPY 2 Work", "1 ").await,
        ["1 OK COPY completed"]
    );
    assert_eq!(
        client.ask("2 COPY 1 Nope", "2 ").await,
        ["2 NO [TRYCREATE] no such mailbox"]
    );
    let account = daemon.lock().unwrap();
    let copied = &account.mailbox("Work").unwrap().messages[0];
    assert_eq!((copied.uid, copied.raw.as_slice()), (1, SECOND.as_bytes()));
}

#[tokio::test]
async fn search_by_flags_headers_and_dates() {
    let (_server, mut client, _daemon) = selected("SELECT").await;
    let search = async |client: &mut TestClient, criteria: &str| {
        client.ask(&format!("1 SEARCH {criteria}"), "1 ").await[0].clone()
    };
    assert_eq!(search(&mut client, "SEEN").await, "* SEARCH 1");
    assert_eq!(search(&mut client, "SUBJECT second").await, "* SEARCH 2");
    assert_eq!(search(&mut client, "SINCE 1-Feb-2026").await, "* SEARCH 2");
    assert_eq!(search(&mut client, "NOT FROM ann").await, "* SEARCH 2");
    assert_eq!(
        search(&mut client, "OR SEEN BODY second").await,
        "* SEARCH 1 2"
    );
    assert_eq!(search(&mut client, "DELETED").await, "* SEARCH");
}
