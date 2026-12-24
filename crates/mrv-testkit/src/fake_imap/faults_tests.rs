use std::time::{Duration, Instant};

use super::*;
use crate::fake_imap::FakeImap;
use crate::fake_imap::model::FakeMessage;
use crate::fake_server::test_client::TestClient;

async fn signed_in(options: FakeImap) -> (crate::FakeServer, TestClient) {
    options
        .daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(FakeMessage::new("Subject: x\r\n\r\nbody\r\n"));
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    client.ask("1 LOGIN user password", "1 ").await;
    (server, client)
}

#[test]
fn text_faults_rewrite_the_lines_they_target() {
    assert_eq!(
        trailing_delimiter("* LIST (\\HasNoChildren) \"/\" \"Projects\""),
        "* LIST (\\HasNoChildren) \"/\" \"Projects/\""
    );
    assert_eq!(
        trailing_delimiter("* LIST () \"/\" \"\""),
        "* LIST () \"/\" \"\""
    );
    assert_eq!(trailing_delimiter("2 OK done"), "2 OK done");
    assert_eq!(
        zimbra_uid_modseq("* 1 FETCH (UID 5 MODSEQ (7) FLAGS ())"),
        "* 1 FETCH (UID 5MODSEQ (7) FLAGS ())"
    );
    assert_eq!(
        zimbra_uid_modseq("* STATUS \"x\" (MODSEQ 1)"),
        "* STATUS \"x\" (MODSEQ 1)"
    );
    assert_eq!(
        literal_split(b"* 1 FETCH (BODY[] {10}\r\n0123456789)"),
        Some(29)
    );
    assert_eq!(literal_split(b"2 OK done"), None);
}

#[tokio::test]
async fn a_canned_no_answers_the_next_command_only() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    let (_server, mut client) = signed_in(options).await;
    faults.arm(Fault::RespondNo("busy, try later"));
    assert_eq!(
        client.ask("2 LIST \"\" \"*\"", "2 ").await,
        ["2 NO busy, try later"]
    );
    let again = client.ask("3 LIST \"\" \"*\"", "3 ").await;
    assert_eq!(again.last().unwrap(), "3 OK LIST completed");
    faults.arm(Fault::RespondBad("what?"));
    assert_eq!(client.ask("4 NOOP", "4 ").await, ["4 BAD what?"]);
}

#[tokio::test]
async fn select_can_omit_uidnext_and_fetch_can_glue_uid_to_modseq() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    let (_server, mut client) = signed_in(options).await;
    faults.arm(Fault::OmitUidNext);
    faults.arm(Fault::ZimbraUidModseq);
    let select = client.ask("2 SELECT INBOX", "2 ").await;
    assert!(!select.iter().any(|l| l.contains("UIDNEXT")), "{select:?}");
    let fetch = client.ask("3 FETCH 1 (UID MODSEQ)", "3 ").await;
    assert_eq!(fetch[0], "* 1 FETCH (UID 1MODSEQ (2))");
}

#[tokio::test]
async fn list_can_add_a_trailing_delimiter() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    options
        .daemon
        .lock()
        .unwrap()
        .create_mailbox("Projects")
        .unwrap();
    let (_server, mut client) = signed_in(options).await;
    faults.arm(Fault::TrailingDelimiter);
    let list = client.ask("2 LIST \"\" \"*\"", "2 ").await;
    assert!(
        list.contains(&"* LIST () \"/\" \"Projects/\"".to_owned()),
        "{list:?}"
    );
    assert!(
        list.contains(&"* LIST () \"/\" \"INBOX/\"".to_owned()),
        "{list:?}"
    );
}

#[tokio::test]
async fn delay_and_split_crlf_keep_the_protocol_intact() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    let (_server, mut client) = signed_in(options).await;
    faults.arm(Fault::Delay(Duration::from_millis(120)));
    faults.arm(Fault::SplitCrlf);
    faults.arm(Fault::SplitLiteral);
    let started = Instant::now();
    assert_eq!(client.ask("2 NOOP", "2 ").await, ["2 OK NOOP completed"]);
    assert!(started.elapsed() >= Duration::from_millis(120));
    client.ask("3 SELECT INBOX", "3 ").await;
    client.send("4 FETCH 1 (BODY.PEEK[])").await;
    assert_eq!(client.line().await, "* 1 FETCH (BODY[] {20}");
    assert_eq!(client.line().await, "Subject: x");
    assert_eq!(client.line().await, "");
    assert_eq!(client.line().await, "body");
    assert_eq!(client.line().await, ")");
    assert_eq!(client.line().await, "4 OK FETCH completed");
}

#[tokio::test]
async fn the_connection_drops_after_the_armed_byte_count() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    let (_server, mut client) = signed_in(options).await;
    faults.arm(Fault::DropAfterBytes(10));
    client.send("2 LIST \"\" \"*\"").await;
    // Whatever arrives is cut short, then the client reads EOF.
    let mut lines = Vec::new();
    loop {
        let line = client.line().await;
        if line.is_empty() {
            break;
        }
        lines.push(line);
    }
    assert!(lines.iter().all(|l| !l.starts_with("2 OK")), "{lines:?}");
}
