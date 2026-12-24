use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::fake_imap::{FakeImap, Flow, SessionCtx};
use crate::fake_server::test_client::TestClient;

/// Advertises `XTEST` and answers NOOP itself.
struct LoudNoop;

#[async_trait::async_trait]
impl ImapExtension for LoudNoop {
    fn capabilities(&self) -> Vec<String> {
        vec!["XTEST".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body != CommandBody::Noop {
            return Ok(None);
        }
        ctx.tagged(command.tag.as_ref(), "OK loud noop").await?;
        Ok(Some(Flow::Continue))
    }
}

async fn client(options: FakeImap) -> (crate::FakeServer, TestClient) {
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    (server, client)
}

#[tokio::test]
async fn an_extension_adds_capabilities_and_takes_commands_first() {
    let (_server, mut client) = client(FakeImap::default().extension(LoudNoop)).await;
    let capability = client.ask("1 CAPABILITY", "1 ").await;
    assert_eq!(
        capability[0],
        "* CAPABILITY IMAP4rev1 CLIENTID XTEST AUTH=CRAM-MD5 AUTH=PLAIN AUTH=LOGIN"
    );
    assert_eq!(client.ask("2 NOOP", "2 ").await, ["2 OK loud noop"]);
    // Commands it leaves alone reach the base server.
    assert_eq!(
        client.ask("3 LOGIN user password", "3 ").await,
        ["3 OK authenticated"]
    );
}

#[tokio::test]
async fn extensions_still_obey_the_state_rules() {
    let (_server, mut client) = client(FakeImap::default().extension(LoudNoop)).await;
    let reply = client.ask("1 SELECT INBOX", "1 ").await;
    assert_eq!(reply, ["1 BAD illegal command for current state 0"]);
}

#[tokio::test]
async fn oauth_logins_need_the_oauth2_extension() {
    let options = FakeImap {
        mechanisms: vec!["XOAUTH2".into()],
        ..FakeImap::default()
    };
    let (_server, mut client) = client(options).await;
    let capability = client.ask("1 CAPABILITY", "1 ").await;
    assert!(!capability[0].contains("SASL-IR"));
    let refused = client.ask("2 AUTHENTICATE XOAUTH2 dXNlcj0=", "2 ").await;
    assert_eq!(refused, ["2 NO AUTH XOAUTH2 not supported"]);
}

#[tokio::test]
async fn the_transcript_records_both_sides_without_secrets() {
    let options = FakeImap::default();
    let transcript = options.transcript.clone();
    let _guard = transcript.guard();
    let (server, mut client) = client(options).await;
    client.ask("1 AUTHENTICATE PLAIN", "+").await;
    client.ask("AHVzZXIAcGFzc3dvcmQ=", "1 ").await;
    let mut second = TestClient::plain(&server).await;
    second.line().await;
    second.ask("2 LOGIN user password", "2 ").await;
    assert_eq!(
        transcript.lines(),
        [
            "S: * OK IMAP4rev1 Fakeserver started up",
            "C: 1 AUTHENTICATE PLAIN",
            "S: +",
            "C: ***",
            "S: 1 OK Hello friend!",
            "S: * OK IMAP4rev1 Fakeserver started up",
            "C: 2 LOGIN user ***",
            "S: 2 OK authenticated",
        ]
    );
}
