//! Replies that arrive in awkward pieces (`nsImapServerResponseParser.cpp`
//! reads lines across buffers), very long lines (`test_imapLongLine.js`)
//! and sequence numbers no mailbox has (`test_imapHugeFetchIndex.js`).
#![allow(clippy::unwrap_used)]

mod quirks_support;

use std::io;

use imap_next::imap_types::command::{Command, CommandBody};
use imap_next::imap_types::fetch::{MessageDataItem, Section};
use imap_next::imap_types::response::Data;
use mrv_testkit::fake_imap::extensions::ImapExtension;
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Fault, Flow, SessionCtx};

use quirks_support::connect;

const MESSAGE: &str = "Subject: split\r\n\r\nfirst half, second half\r\n";

/// Sends `lines` untagged before every CAPABILITY reply, as the Thunderbird
/// tests patch `CAPABILITY`.
struct BeforeCapability(Vec<String>);

#[async_trait::async_trait]
impl ImapExtension for BeforeCapability {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body == CommandBody::Capability {
            for line in &self.0 {
                ctx.send(line).await?;
            }
        }
        Ok(None)
    }
}

fn with_message(options: FakeImap) -> FakeImap {
    options
        .daemon
        .lock()
        .unwrap()
        .mailbox_mut("INBOX")
        .unwrap()
        .add_message(FakeMessage::new(MESSAGE));
    options
}

#[tokio::test]
async fn crlf_and_literals_split_across_reads_still_parse() {
    let options = with_message(FakeImap::default());
    let faults = options.faults.clone();
    let server = options.start().await.unwrap();
    let mut conn = connect(&server).await;
    faults.arm(Fault::SplitCrlf);
    faults.arm(Fault::SplitLiteral);
    conn.execute_ok(CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    let fetch = CommandBody::fetch("1", vec![body_peek()], false).unwrap();
    let completed = conn.execute_ok(fetch).await.unwrap();
    let body = completed.data.iter().find_map(|data| match data {
        Data::Fetch { items, .. } => items.as_ref().iter().find_map(|item| match item {
            MessageDataItem::BodyExt { data, .. } => data.0.as_ref().map(|d| d.as_ref().to_vec()),
            _ => None,
        }),
        _ => None,
    });
    assert_eq!(body.unwrap(), MESSAGE.as_bytes());
    conn.execute_ok(CommandBody::Noop).await.unwrap();
}

fn body_peek() -> imap_next::imap_types::fetch::MessageDataItemName<'static> {
    imap_next::imap_types::fetch::MessageDataItemName::BodyExt {
        section: None::<Section<'static>>,
        partial: None,
        peek: true,
    }
}

// test_imapLongLine.js, test_lineAtLimit: a 64 KiB untagged line is read.
#[tokio::test]
async fn a_very_long_line_is_read_whole() {
    let long = format!("* OK {}", "x".repeat(64 * 1024 - 5));
    let options = FakeImap::default().extension(BeforeCapability(vec![long]));
    let server = options.start().await.unwrap();
    let mut conn = connect(&server).await;
    let completed = conn.execute_ok(CommandBody::Capability).await.unwrap();
    assert_eq!(completed.untagged.len(), 1);
    assert!(completed.untagged[0].text.as_ref().len() > 60_000);
    conn.execute_ok(CommandBody::Noop).await.unwrap();
}

// test_imapHugeFetchIndex.js: unsolicited FETCHes with huge sequence
// numbers are ignored and the connection stays usable.
#[tokio::test]
async fn huge_sequence_numbers_leave_the_connection_usable() {
    let lines = vec![
        "* 16777217 FETCH (UID 1 FLAGS ())".to_owned(),
        "* 1073741823 FETCH (UID 1 FLAGS ())".to_owned(),
    ];
    let options = FakeImap::default().extension(BeforeCapability(lines));
    let server = options.start().await.unwrap();
    let mut conn = connect(&server).await;
    let completed = conn.execute_ok(CommandBody::Capability).await.unwrap();
    let fetches = completed
        .data
        .iter()
        .filter(|d| matches!(d, Data::Fetch { .. }))
        .count();
    assert_eq!(fetches, 2, "parsed, not fatal");
    conn.execute_ok(CommandBody::Noop).await.unwrap();
    assert!(conn.is_usable());
}
