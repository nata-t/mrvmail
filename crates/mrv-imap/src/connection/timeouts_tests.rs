use std::io;
use std::time::Duration;

use imap_next::imap_types::command::{Command, CommandBody};
use imap_next::imap_types::extensions::binary::LiteralOrLiteral8;
use imap_next::imap_types::mailbox::Mailbox;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::extensions::ImapExtension;
use mrv_testkit::fake_imap::{FakeImap, Flow, SessionCtx};
use mrv_types::Security;
use tokio::time::Instant;

use crate::{AccountImapSettings, Endpoint, ImapConnection, ImapError};

/// Never answers the command with this name.
struct Silent(&'static str);

#[async_trait::async_trait]
impl ImapExtension for Silent {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        _: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        Ok((command.body.name() == self.0).then_some(Flow::Continue))
    }
}

async fn connected(options: FakeImap) -> (FakeServer, ImapConnection) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let connection = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    (server, connection)
}

// The clock is paused only once the session is up: a paused clock jumps
// ahead whenever every task waits, also on a socket that has data coming.
#[tokio::test]
async fn a_silent_server_times_out_after_100_seconds_and_is_dropped() {
    let (_server, mut connection) = connected(FakeImap::default().extension(Silent("NOOP"))).await;
    tokio::time::pause();
    let started = Instant::now();
    let error = connection.execute(CommandBody::Noop).await.err().unwrap();
    assert!(matches!(error, ImapError::Timeout), "{error:?}");
    assert_eq!(started.elapsed().as_secs(), 100);
    let after = connection
        .execute(CommandBody::Capability)
        .await
        .err()
        .unwrap();
    assert!(matches!(after, ImapError::Network(_)), "{after:?}");
}

// nsImapProtocol.cpp gAppendTimeout: APPEND should answer at once.
#[tokio::test]
async fn append_gets_twenty_seconds() {
    let (_server, mut connection) =
        connected(FakeImap::default().extension(Silent("APPEND"))).await;
    connection
        .execute_ok(CommandBody::login("user", "password").unwrap())
        .await
        .unwrap();
    tokio::time::pause();
    let message =
        imap_next::imap_types::core::Literal::try_from(b"Subject: x\r\n\r\n".to_vec()).unwrap();
    let append = CommandBody::Append {
        mailbox: Mailbox::Inbox,
        flags: vec![],
        date: None,
        message: LiteralOrLiteral8::Literal(message),
    };
    let started = Instant::now();
    let error = connection.execute(append).await.err().unwrap();
    assert!(matches!(error, ImapError::Timeout), "{error:?}");
    assert_eq!(started.elapsed().as_secs(), 20);
}

#[tokio::test(start_paused = true)]
async fn a_server_that_never_greets_times_out_after_160_seconds() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, listener.local_addr().unwrap());
    let holder = tokio::spawn(async move { listener.accept().await.map(|(stream, _)| stream) });
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let started = Instant::now();
    let error = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .err()
        .unwrap();
    assert!(matches!(error, ImapError::Timeout), "{error:?}");
    assert_eq!(started.elapsed(), Duration::from_secs(160));
    holder.abort();
}

/// Sends a tagged reply for a command nobody sent before answering ID.
struct OutOfStep;

#[async_trait::async_trait]
impl ImapExtension for OutOfStep {
    fn capabilities(&self) -> Vec<String> {
        vec!["ID".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body.name() != "ID" {
            return Ok(None);
        }
        ctx.send("X1 OK Not the response you're looking for")
            .await?;
        ctx.send("* ID NIL").await?;
        ctx.tagged(command.tag.as_ref(), "OK Success").await?;
        Ok(Some(Flow::Continue))
    }
}

// Ported from test_imapOutOfStepResponse.js: the session is lost and the
// connection dropped.
#[tokio::test]
async fn a_reply_out_of_step_drops_the_connection() {
    let (_server, mut connection) = connected(FakeImap::default().extension(OutOfStep)).await;
    connection
        .execute_ok(CommandBody::login("user", "password").unwrap())
        .await
        .unwrap();
    let error = connection
        .after_authenticated(&AccountImapSettings::default())
        .await
        .err()
        .unwrap();
    assert!(matches!(error, ImapError::Protocol(_)), "{error:?}");
    let after = connection.execute(CommandBody::Noop).await.err().unwrap();
    assert!(matches!(after, ImapError::Network(_)), "{after:?}");
}
