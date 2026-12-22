use mrv_net::testing::MapDialer;
use mrv_net::{CertProblemKind, Fingerprint};
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{Credentials, FakeServer, TlsMode};
use mrv_types::Security;

use super::*;

const HOST: &str = "localhost";

struct Fake {
    server: FakeServer,
    dialer: MapDialer,
}

async fn start(options: FakeSmtp) -> Fake {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new()
        .route(HOST, 587, server.addr())
        .route(HOST, 465, server.addr());
    Fake { server, dialer }
}

fn smtp(security: Security, auth: AuthMethod) -> ServerConfig {
    ServerConfig {
        protocol: Protocol::Smtp,
        host: HOST.into(),
        port: if security == Security::Tls { 465 } else { 587 },
        security,
        auth,
        auth_alternatives: vec![],
        username: "user".into(),
    }
}

fn pinned(server: &FakeServer) -> TlsPolicy {
    TlsPolicy::Pinned {
        sha256: Fingerprint(server.cert().sha256()),
    }
}

async fn verify(fake: &Fake, server: &ServerConfig, secret: &str) -> Result<(), VerifyError> {
    let secret = Secret::new(secret.into());
    verify_smtp(&fake.dialer, server, &secret, pinned(&fake.server)).await
}

#[tokio::test]
async fn a_password_signs_in_with_an_inline_plain() {
    let fake = start(FakeSmtp::default()).await;
    let server = smtp(Security::None, AuthMethod::Password);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(fake.server.commands(), ["EHLO", "AUTH PLAIN", "QUIT"]);
}

#[tokio::test]
async fn a_wrong_password_tries_plain_then_login() {
    let fake = start(FakeSmtp::default()).await;
    let server = smtp(Security::None, AuthMethod::Password);
    let error = verify(&fake, &server, "hunter2").await.unwrap_err();
    assert!(matches!(error, VerifyError::AuthFailed));
    assert!(!format!("{error:?} {error}").contains("hunter2"));
    assert_eq!(
        fake.server.commands(),
        ["EHLO", "AUTH PLAIN", "AUTH LOGIN", "QUIT"]
    );
}

#[tokio::test]
async fn cram_md5_and_login_answer_challenges() {
    let fake = start(FakeSmtp::default()).await;
    verify(
        &fake,
        &smtp(Security::None, AuthMethod::CramMd5),
        "password",
    )
    .await
    .unwrap();
    let options = FakeSmtp {
        mechanisms: vec!["LOGIN".into()],
        ..FakeSmtp::default()
    };
    let login_only = start(options).await;
    let server = smtp(Security::None, AuthMethod::Password);
    verify(&login_only, &server, "password").await.unwrap();
    assert_eq!(fake.server.commands()[1], "AUTH CRAM-MD5");
    assert_eq!(login_only.server.commands()[1], "AUTH LOGIN");
}

#[tokio::test]
async fn a_long_plain_response_waits_for_the_challenge() {
    let long_name = "u".repeat(400);
    let options = FakeSmtp {
        accepted: Credentials {
            username: long_name.clone(),
            password: "password".into(),
        },
        ..FakeSmtp::default()
    };
    let fake = start(options).await;
    let mut server = smtp(Security::None, AuthMethod::Password);
    server.username = long_name;
    verify(&fake, &server, "password").await.unwrap();
}

#[tokio::test]
async fn starttls_upgrades_and_says_ehlo_again() {
    let fake = start(FakeSmtp::with_tls(TlsMode::StartTls)).await;
    let server = smtp(Security::StartTls, AuthMethod::Password);
    verify(&fake, &server, "password").await.unwrap();
    assert_eq!(
        fake.server.commands(),
        ["EHLO", "STARTTLS", "EHLO", "AUTH PLAIN", "QUIT"]
    );
}

// SmtpClient: STARTTLS required but not advertised is `smtp-starttls-failed`.
#[tokio::test]
async fn a_missing_starttls_is_an_error_before_any_password() {
    let fake = start(FakeSmtp::default()).await;
    let server = smtp(Security::StartTls, AuthMethod::Password);
    let result = verify(&fake, &server, "password").await;
    assert!(matches!(result, Err(VerifyError::StartTlsMissing)));
    assert_eq!(fake.server.commands(), ["EHLO"]);
}

#[tokio::test]
async fn no_sign_in_or_no_auth_line_needs_only_ehlo() {
    let fake = start(FakeSmtp::default()).await;
    verify(&fake, &smtp(Security::None, AuthMethod::None), "")
        .await
        .unwrap();
    let options = FakeSmtp {
        mechanisms: vec![],
        ..FakeSmtp::default()
    };
    let no_auth = start(options).await;
    let server = smtp(Security::None, AuthMethod::Password);
    verify(&no_auth, &server, "password").await.unwrap();
    assert_eq!(fake.server.commands(), ["EHLO", "QUIT"]);
    assert_eq!(no_auth.server.commands(), ["EHLO", "QUIT"]);
}

#[tokio::test]
async fn an_untrusted_certificate_is_reported_until_pinned() {
    let fake = start(FakeSmtp::with_tls(TlsMode::Implicit)).await;
    let server = smtp(Security::Tls, AuthMethod::Password);
    let secret = Secret::new("password".into());
    let refused = verify_smtp(&fake.dialer, &server, &secret, TlsPolicy::Verify).await;
    let Err(VerifyError::Cert(problem)) = refused else {
        panic!("expected a certificate problem, got {refused:?}");
    };
    assert_eq!(problem.kind, CertProblemKind::Untrusted);
    verify(&fake, &server, "password").await.unwrap();
}

#[tokio::test]
async fn ssl_tls_on_a_plain_port_is_not_tls() {
    let fake = start(FakeSmtp::default()).await;
    let mut server = smtp(Security::Tls, AuthMethod::Password);
    server.port = 587;
    let result = verify(&fake, &server, "password").await;
    assert!(matches!(result, Err(VerifyError::NotTls)), "{result:?}");
}

#[tokio::test(start_paused = true)]
async fn starttls_on_an_implicit_tls_port_gets_no_greeting() {
    let fake = start(FakeSmtp {
        tls: TlsMode::Implicit,
        ..FakeSmtp::default()
    })
    .await;
    let mut server = smtp(Security::StartTls, AuthMethod::Password);
    server.port = 465;
    let result = verify(&fake, &server, "password").await;
    assert!(matches!(result, Err(VerifyError::NoGreeting)), "{result:?}");
}
