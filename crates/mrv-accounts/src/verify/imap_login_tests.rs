use mrv_net::testing::MapDialer;
use mrv_net::{CertProblemKind, Fingerprint};
use mrv_testkit::fake_imap::{CramMd5Reply, FakeImap};
use mrv_testkit::{FakeServer, TlsMode};
use mrv_types::{AuthMethod, Security};

use super::*;

const HOST: &str = "localhost";

struct Fake {
    server: FakeServer,
    dialer: MapDialer,
}

async fn start(options: FakeImap) -> Fake {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new()
        .route(HOST, 143, server.addr())
        .route(HOST, 993, server.addr());
    Fake { server, dialer }
}

fn imap(security: Security, auth: AuthMethod) -> ServerConfig {
    ServerConfig {
        protocol: Protocol::Imap,
        host: HOST.into(),
        port: if security == Security::Tls { 993 } else { 143 },
        security,
        auth,
        auth_alternatives: vec![],
        username: "user".into(),
    }
}

fn password(text: &str) -> Secret {
    Secret::new(text.into())
}

fn pinned(server: &FakeServer) -> TlsPolicy {
    TlsPolicy::Pinned {
        sha256: Fingerprint(server.cert().sha256()),
    }
}

async fn verify(fake: &Fake, server: &ServerConfig, secret: &str) -> Result<(), VerifyError> {
    let tls = pinned(&fake.server);
    verify_imap(&fake.dialer, server, &password(secret), tls).await
}

fn mechanisms(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[tokio::test]
async fn a_password_signs_in_with_plain_first() {
    let fake = start(FakeImap::default()).await;
    let server = imap(Security::None, AuthMethod::Password);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(
        fake.server.commands(),
        ["CAPABILITY", "AUTHENTICATE PLAIN", "LOGOUT"]
    );
}

// MarkAuthMethodAsFailed: each refused mechanism is dropped for the next.
#[tokio::test]
async fn a_wrong_password_tries_every_cleartext_mechanism() {
    let fake = start(FakeImap::default()).await;
    let server = imap(Security::None, AuthMethod::Password);
    let error = verify(&fake, &server, "hunter2").await.unwrap_err();
    assert!(matches!(error, VerifyError::AuthFailed));
    assert!(!format!("{error:?} {error}").contains("hunter2"));
    assert_eq!(
        fake.server.commands(),
        [
            "CAPABILITY",
            "AUTHENTICATE PLAIN",
            "AUTHENTICATE LOGIN",
            "LOGIN",
            "LOGOUT"
        ]
    );
}

#[tokio::test]
async fn only_advertised_mechanisms_are_tried() {
    let options = FakeImap {
        mechanisms: mechanisms(&["LOGIN"]),
        ..FakeImap::default()
    };
    let fake = start(options).await;
    let server = imap(Security::None, AuthMethod::Password);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(fake.server.commands()[1], "AUTHENTICATE LOGIN");
}

#[tokio::test]
async fn the_login_command_quotes_its_arguments() {
    let options = FakeImap {
        mechanisms: vec![],
        accepted: mrv_testkit::Credentials {
            username: "user".into(),
            password: r#"pa ss"wo\rd"#.into(),
        },
        ..FakeImap::default()
    };
    let fake = start(options).await;
    let server = imap(Security::None, AuthMethod::Password);
    verify(&fake, &server, r#"pa ss"wo\rd"#).await.unwrap();
    assert_eq!(fake.server.commands(), ["CAPABILITY", "LOGIN", "LOGOUT"]);
}

#[tokio::test]
async fn logindisabled_leaves_nothing_to_try() {
    let options = FakeImap {
        mechanisms: vec![],
        login_disabled: true,
        ..FakeImap::default()
    };
    let fake = start(options).await;
    let server = imap(Security::None, AuthMethod::Password);
    let error = verify(&fake, &server, "password").await.unwrap_err();
    assert!(matches!(error, VerifyError::AuthFailed));
    assert_eq!(fake.server.commands(), ["CAPABILITY", "LOGOUT"]);
}

#[tokio::test]
async fn cram_md5_proves_the_password() {
    let fake = start(FakeImap::default()).await;
    let server = imap(Security::None, AuthMethod::CramMd5);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(fake.server.commands()[1], "AUTHENTICATE CRAM-MD5");
    let wrong = verify(&fake, &server, "wrong").await;
    assert!(matches!(wrong, Err(VerifyError::AuthFailed)));
}

// Ported from test_imapCramMD5NoChallenge.js: an `OK` without a challenge
// is no login, and the client gives up after CAPABILITY and AUTHENTICATE.
#[tokio::test]
async fn test_imap_cram_md5_no_challenge() {
    for reply in [CramMd5Reply::TaggedOk, CramMd5Reply::TaggedNo] {
        let options = FakeImap {
            mechanisms: mechanisms(&["CRAM-MD5"]),
            cram_md5_reply: reply,
            ..FakeImap::default()
        };
        let fake = start(options).await;
        let server = imap(Security::None, AuthMethod::CramMd5);
        let result = verify(&fake, &server, "password").await;
        assert!(matches!(result, Err(VerifyError::AuthFailed)), "{reply:?}");
        let commands = fake.server.commands();
        assert_eq!(commands[..2], ["CAPABILITY", "AUTHENTICATE CRAM-MD5"]);
    }
}

#[tokio::test]
async fn starttls_upgrades_and_asks_for_capabilities_again() {
    let fake = start(FakeImap::with_tls(TlsMode::StartTls)).await;
    let server = imap(Security::StartTls, AuthMethod::Password);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(
        fake.server.commands(),
        [
            "CAPABILITY",
            "STARTTLS",
            "CAPABILITY",
            "AUTHENTICATE PLAIN",
            "LOGOUT"
        ]
    );
}

#[tokio::test]
async fn a_missing_starttls_is_an_error_before_any_password() {
    let fake = start(FakeImap::default()).await;
    let server = imap(Security::StartTls, AuthMethod::Password);
    let result = verify(&fake, &server, "password").await;
    assert!(matches!(result, Err(VerifyError::StartTlsMissing)));
    assert_eq!(fake.server.commands(), ["CAPABILITY"]);
}

#[tokio::test]
async fn an_untrusted_certificate_is_reported_until_pinned() {
    let fake = start(FakeImap::with_tls(TlsMode::Implicit)).await;
    let server = imap(Security::Tls, AuthMethod::Password);
    let secret = password("password");
    let refused = verify_imap(&fake.dialer, &server, &secret, TlsPolicy::Verify).await;
    let Err(VerifyError::Cert(problem)) = refused else {
        panic!("expected a certificate problem, got {refused:?}");
    };
    assert_eq!(problem.kind, CertProblemKind::Untrusted);
    assert_eq!(problem.sha256, Fingerprint(fake.server.cert().sha256()));
    verify(&fake, &server, "password").await.unwrap();
}

#[tokio::test]
async fn an_unreachable_server_is_a_network_error() {
    let server = imap(Security::None, AuthMethod::Password);
    let result = verify_imap(
        &MapDialer::new(),
        &server,
        &password("p"),
        TlsPolicy::Verify,
    )
    .await;
    assert!(matches!(result, Err(VerifyError::Network(_))));
}

/// A server that accepts the connection, writes `greeting` and then says
/// nothing more.
async fn mute_server(greeting: &'static [u8]) -> MapDialer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dialer = MapDialer::new().route(HOST, 143, listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut held, _) = listener.accept().await.unwrap();
        tokio::io::AsyncWriteExt::write_all(&mut held, greeting)
            .await
            .unwrap();
        std::future::pending::<()>().await;
    });
    dialer
}

#[tokio::test(start_paused = true)]
async fn a_server_silent_after_its_greeting_times_out() {
    let dialer = mute_server(b"* OK ready\r\n").await;
    let server = imap(Security::None, AuthMethod::Password);
    let result = verify_imap(&dialer, &server, &password("p"), TlsPolicy::Verify).await;
    assert!(matches!(result, Err(VerifyError::Timeout)));
}

#[tokio::test(start_paused = true)]
async fn a_server_without_a_greeting_wants_tls() {
    let dialer = mute_server(b"").await;
    let server = imap(Security::None, AuthMethod::Password);
    let result = verify_imap(&dialer, &server, &password("p"), TlsPolicy::Verify).await;
    assert!(matches!(result, Err(VerifyError::NoGreeting)));
}

// The user's manual test: SSL/TLS chosen for a port that speaks plain text.
#[tokio::test]
async fn ssl_tls_on_a_plain_port_is_not_tls() {
    let fake = start(FakeImap::with_tls(TlsMode::Plain)).await;
    let result = verify(
        &fake,
        &imap(Security::Tls, AuthMethod::Password),
        "password",
    )
    .await;
    assert!(matches!(result, Err(VerifyError::NotTls)), "{result:?}");
}

// And the reverse: STARTTLS chosen for an implicit-TLS port, which waits
// for a handshake without a word.
#[tokio::test(start_paused = true)]
async fn starttls_on_an_implicit_tls_port_gets_no_greeting() {
    let fake = start(FakeImap::with_tls(TlsMode::Implicit)).await;
    let result = verify(
        &fake,
        &imap(Security::StartTls, AuthMethod::Password),
        "password",
    )
    .await;
    assert!(matches!(result, Err(VerifyError::NoGreeting)), "{result:?}");
}
