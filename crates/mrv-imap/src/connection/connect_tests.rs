use std::io;

use imap_next::imap_types::command::{Command, CommandBody};
use mrv_net::testing::MapDialer;
use mrv_net::{Fingerprint, TlsPolicy};
use mrv_testkit::fake_imap::extensions::ImapExtension;
use mrv_testkit::fake_imap::{FakeImap, Flow, SessionCtx};
use mrv_testkit::{FakeServer, TlsMode};
use mrv_types::Security;

use super::{CapabilityFlags, Endpoint, ImapConnection};
use crate::ImapError;

const HOST: &str = "localhost";

async fn connect(server: &FakeServer, security: Security) -> Result<ImapConnection, ImapError> {
    let dialer = MapDialer::new().route(HOST, 143, server.addr());
    let pinned = TlsPolicy::Pinned {
        sha256: Fingerprint(server.cert().sha256()),
    };
    ImapConnection::connect(&dialer, &Endpoint::new(HOST, 143, security), pinned).await
}

#[tokio::test]
async fn implicit_tls_reads_the_greeting_and_capabilities() {
    let server = FakeImap::with_tls(TlsMode::Implicit).start().await.unwrap();
    let connection = connect(&server, Security::Tls).await.unwrap();
    assert!(connection.is_tls());
    assert!(!connection.is_preauthenticated());
    let capabilities = connection.capabilities();
    assert!(capabilities.has(CapabilityFlags::IMAP4REV1));
    assert_eq!(
        capabilities.auth_mechanisms(),
        ["CRAM-MD5", "PLAIN", "LOGIN"]
    );
    assert_eq!(server.commands(), ["CAPABILITY"]);
}

// Ported from test_imapStartTLS.js (a): STARTTLS, then fresh capabilities.
#[tokio::test]
async fn starttls_upgrades_and_asks_for_capabilities_again() {
    let server = FakeImap::with_tls(TlsMode::StartTls).start().await.unwrap();
    let connection = connect(&server, Security::StartTls).await.unwrap();
    assert!(connection.is_tls());
    assert!(!connection.capabilities().has(CapabilityFlags::STARTTLS));
    assert_eq!(server.commands(), ["CAPABILITY", "STARTTLS", "CAPABILITY"]);
}

#[tokio::test]
async fn starttls_required_but_not_offered_fails_before_any_login() {
    let server = FakeImap::default().start().await.unwrap();
    let error = connect(&server, Security::StartTls).await.err().unwrap();
    assert!(matches!(error, ImapError::StartTlsUnavailable), "{error:?}");
    assert_eq!(server.commands(), ["CAPABILITY"]);
}

/// Answers STARTTLS with `NO`, or hangs up on it (`dropOnStartTLS`).
struct BrokenStartTls {
    hang_up: bool,
}

#[async_trait::async_trait]
impl ImapExtension for BrokenStartTls {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body != CommandBody::StartTLS {
            return Ok(None);
        }
        if self.hang_up {
            return Ok(Some(Flow::Close));
        }
        ctx.tagged(
            command.tag.as_ref(),
            "NO STARTTLS is not available right now",
        )
        .await?;
        Ok(Some(Flow::Continue))
    }
}

// Ported from test_imapStartTLS.js (b): a refused STARTTLS fails at once.
#[tokio::test]
async fn a_refused_starttls_fails_without_waiting() {
    let options =
        FakeImap::with_tls(TlsMode::StartTls).extension(BrokenStartTls { hang_up: false });
    let server = options.start().await.unwrap();
    let error = connect(&server, Security::StartTls).await.err().unwrap();
    assert!(matches!(error, ImapError::StartTlsUnavailable), "{error:?}");
}

// Ported from test_starttlsFailure.js: the server drops the connection.
#[tokio::test]
async fn a_server_that_hangs_up_on_starttls_is_a_network_error() {
    let options = FakeImap::with_tls(TlsMode::StartTls).extension(BrokenStartTls { hang_up: true });
    let server = options.start().await.unwrap();
    let error = connect(&server, Security::StartTls).await.err().unwrap();
    assert!(matches!(error, ImapError::Network(_)), "{error:?}");
}

// Ported from test_imapStartTLS.js (c): a BYE greeting.
#[tokio::test]
async fn a_bye_greeting_is_refused() {
    let options = FakeImap {
        greeting: "* BYE Call 555-0100 to activate".into(),
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let error = connect(&server, Security::None).await.err().unwrap();
    assert!(matches!(error, ImapError::Bye), "{error:?}");
}

#[tokio::test]
async fn a_preauth_greeting_needs_no_login() {
    let options = FakeImap {
        greeting: "* PREAUTH [CAPABILITY IMAP4rev1 IDLE] hi".into(),
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let connection = connect(&server, Security::None).await.unwrap();
    assert!(connection.is_preauthenticated());
    // From the greeting's [CAPABILITY …] code: no CAPABILITY command needed.
    let expected = CapabilityFlags::IMAP4REV1 | CapabilityFlags::IDLE;
    assert_eq!(connection.capabilities().flags(), expected);
    assert_eq!(server.commands(), Vec::<String>::new());
}

/// Sends data that only means something after a login, with CAPABILITY.
struct PreAuthJunk;

#[async_trait::async_trait]
impl ImapExtension for PreAuthJunk {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body == CommandBody::Capability {
            ctx.send("* LIST () \"/\" Injected").await?;
            ctx.send("* 1 FETCH (UID 5 FLAGS (\\Deleted))").await?;
            ctx.send("* OK [MYRIGHTS lrswipkxtecda] hi").await?;
        }
        Ok(None)
    }
}

// Ported from test_imapPreAuthUntaggedIgnored.js: only the capabilities count.
#[tokio::test]
async fn untagged_data_before_the_login_is_ignored() {
    let server = FakeImap::default()
        .extension(PreAuthJunk)
        .start()
        .await
        .unwrap();
    let connection = connect(&server, Security::None).await.unwrap();
    assert_eq!(connection.capabilities().auth_mechanisms().len(), 3);
}

/// Answers NOOP with new capabilities in its tagged OK.
struct CapabilityCode;

#[async_trait::async_trait]
impl ImapExtension for CapabilityCode {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body != CommandBody::Noop {
            return Ok(None);
        }
        ctx.tagged(
            command.tag.as_ref(),
            "OK [CAPABILITY IMAP4rev1 MOVE UIDPLUS] done",
        )
        .await?;
        Ok(Some(Flow::Continue))
    }
}

#[tokio::test]
async fn capabilities_follow_a_capability_code_in_any_reply() {
    let server = FakeImap::default()
        .extension(CapabilityCode)
        .start()
        .await
        .unwrap();
    let mut connection = connect(&server, Security::None).await.unwrap();
    assert!(!connection.capabilities().has(CapabilityFlags::MOVE));
    connection.execute_ok(CommandBody::Noop).await.unwrap();
    let expected = CapabilityFlags::IMAP4REV1 | CapabilityFlags::MOVE | CapabilityFlags::UIDPLUS;
    assert_eq!(connection.capabilities().flags(), expected);
}
