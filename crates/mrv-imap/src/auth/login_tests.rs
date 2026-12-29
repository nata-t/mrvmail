use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::extensions::OAuth2;
use mrv_testkit::fake_imap::{CramMd5Reply, FakeImap};
use mrv_testkit::fake_oauth::TokenRegistry;
use mrv_testkit::{FakeServer, OAuthLogins};
use mrv_types::{AuthMethod, Security};
use zeroize::Zeroizing;

use crate::{AccessTokens, Credential, Login};
use crate::{Endpoint, ImapConnection, ImapError};

async fn connected(options: FakeImap) -> (FakeServer, ImapConnection) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let connection = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    (server, connection)
}

fn password(secret: &str) -> Login<'_> {
    Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password(secret),
    }
}

#[tokio::test]
async fn a_password_login_uses_plain_first_and_refreshes_capabilities() {
    let (server, mut connection) = connected(FakeImap::default()).await;
    connection
        .authenticate(&password("password"))
        .await
        .unwrap();
    assert_eq!(
        server.commands(),
        ["CAPABILITY", "AUTHENTICATE PLAIN", "CAPABILITY"]
    );
}

// Ported from test_imapPasswordFailure.js: a wrong password tries PLAIN,
// AUTH=LOGIN and the LOGIN command, each with a fresh exchange.
#[tokio::test]
async fn a_wrong_password_tries_every_offered_mechanism() {
    let (server, mut connection) = connected(FakeImap::default()).await;
    let error = connection
        .authenticate(&password("imaptest"))
        .await
        .err()
        .unwrap();
    assert!(matches!(error, ImapError::Auth), "{error:?}");
    assert_eq!(
        server.commands(),
        [
            "CAPABILITY",
            "AUTHENTICATE PLAIN",
            "AUTHENTICATE LOGIN",
            "LOGIN"
        ]
    );
    assert_eq!(server.usernames(), ["user", "user", "user"]);
}

#[tokio::test]
async fn logindisabled_leaves_out_the_login_command() {
    let options = FakeImap {
        mechanisms: vec!["CRAM-MD5".into()],
        login_disabled: true,
        ..FakeImap::default()
    };
    let (server, mut connection) = connected(options).await;
    let error = connection
        .authenticate(&password("password"))
        .await
        .err()
        .unwrap();
    assert!(matches!(error, ImapError::Auth), "{error:?}");
    assert_eq!(server.commands(), ["CAPABILITY"]);
}

fn cram_md5() -> Login<'static> {
    Login {
        username: "user",
        auth: AuthMethod::CramMd5,
        credential: Credential::Password("password"),
    }
}

#[tokio::test]
async fn cram_md5_answers_the_challenge() {
    let (_server, mut connection) = connected(FakeImap::default()).await;
    connection.authenticate(&cram_md5()).await.unwrap();
}

// Ported from test_imapCramMD5NoChallenge.js: an OK with no challenge isn't
// a login, and no digest is sent.
#[tokio::test]
async fn cram_md5_without_a_challenge_is_not_a_login() {
    let options = FakeImap {
        mechanisms: vec!["CRAM-MD5".into()],
        cram_md5_reply: CramMd5Reply::TaggedOk,
        ..FakeImap::default()
    };
    let (server, mut connection) = connected(options).await;
    let error = connection.authenticate(&cram_md5()).await.err().unwrap();
    assert!(matches!(error, ImapError::Auth), "{error:?}");
    assert_eq!(server.commands(), ["CAPABILITY", "AUTHENTICATE CRAM-MD5"]);
}

/// Hands out tokens in order; `invalidate` moves to the next one.
struct Tokens {
    queue: Mutex<VecDeque<String>>,
    invalidated: AtomicU32,
}

impl Tokens {
    fn new(tokens: &[&str]) -> Self {
        let queue = tokens.iter().map(|t| (*t).to_owned()).collect();
        Self {
            queue: Mutex::new(queue),
            invalidated: AtomicU32::new(0),
        }
    }
}

#[async_trait::async_trait]
impl AccessTokens for Tokens {
    async fn access_token(&self) -> Result<Zeroizing<String>, ImapError> {
        let front = self.queue.lock().unwrap().front().cloned();
        front.map(Zeroizing::new).ok_or(ImapError::Auth)
    }

    async fn invalidate(&self) {
        self.queue.lock().unwrap().pop_front();
        self.invalidated.fetch_add(1, Ordering::SeqCst);
    }
}

fn oauth_server() -> FakeImap {
    let registry = TokenRegistry::default();
    registry.grant("fresh-token", "mail");
    let logins = OAuthLogins {
        registry,
        scope: "mail".into(),
    };
    let options = FakeImap {
        mechanisms: vec!["OAUTHBEARER".into(), "XOAUTH2".into()],
        ..FakeImap::default()
    };
    options.extension(OAuth2::new(logins))
}

#[tokio::test]
async fn an_oauth_login_sends_the_token_with_the_command() {
    let (server, mut connection) = connected(oauth_server()).await;
    let tokens = Tokens::new(&["fresh-token"]);
    let login = Login {
        username: "user",
        auth: AuthMethod::OAuth2,
        credential: Credential::OAuth(&tokens),
    };
    connection.authenticate(&login).await.unwrap();
    assert_eq!(
        server.commands(),
        ["CAPABILITY", "AUTHENTICATE OAUTHBEARER", "CAPABILITY"]
    );
}

// After test_imapAuthStaleChallenge.js: each mechanism starts its own
// exchange, and a refused token is retried once with a fresh one.
#[tokio::test]
async fn a_refused_token_is_retried_once_with_a_fresh_one() {
    let (server, mut connection) = connected(oauth_server()).await;
    let tokens = Tokens::new(&["revoked-token", "fresh-token"]);
    let login = Login {
        username: "user",
        auth: AuthMethod::OAuth2,
        credential: Credential::OAuth(&tokens),
    };
    connection.authenticate(&login).await.unwrap();
    assert_eq!(
        server.commands(),
        [
            "CAPABILITY",
            "AUTHENTICATE OAUTHBEARER",
            "AUTHENTICATE XOAUTH2",
            "AUTHENTICATE OAUTHBEARER",
            "CAPABILITY"
        ]
    );
    assert_eq!(tokens.invalidated.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn two_refused_tokens_end_the_login() {
    let (_server, mut connection) = connected(oauth_server()).await;
    let tokens = Tokens::new(&["revoked-token", "also-revoked"]);
    let login = Login {
        username: "user",
        auth: AuthMethod::OAuth2,
        credential: Credential::OAuth(&tokens),
    };
    let error = connection.authenticate(&login).await.err().unwrap();
    assert!(matches!(error, ImapError::Auth), "{error:?}");
}

// RFC 5530 / nsImapProtocol `fServerUnavailable`: a refusal with
// [UNAVAILABLE] stops the login and is not a wrong password.
#[tokio::test]
async fn an_unavailable_server_is_not_a_refused_login() {
    let options = FakeImap::default();
    let faults = options.faults.clone();
    let (server, mut connection) = connected(options).await;
    faults.arm(mrv_testkit::fake_imap::Fault::RespondNo(
        "[UNAVAILABLE] Too busy",
    ));
    let error = connection
        .authenticate(&password("password"))
        .await
        .err()
        .unwrap();
    assert!(matches!(error, ImapError::Unavailable { .. }), "{error:?}");
    assert_eq!(
        server.commands(),
        ["CAPABILITY", "AUTHENTICATE PLAIN"],
        "no other mechanism"
    );
}
