use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{Credentials, FakeServer, TlsMode};
use mrv_types::{AuthMethod, Protocol, Security};

use super::*;
use crate::verify::logon_order::attempt;
use crate::{ConfigSource, IdentityDraft, ServerConfig};

const HOST: &str = "localhost";
const EMAIL: &str = "user@example.invalid";

/// Both servers sign in with CRAM-MD5 first and a password second
/// (`setupAuthMethods`).
pub(crate) fn config(source: ConfigSource, username: &str) -> AccountConfig {
    let server = |protocol, port| ServerConfig {
        protocol,
        host: HOST.into(),
        port,
        security: Security::None,
        auth: AuthMethod::CramMd5,
        auth_alternatives: vec![AuthMethod::Password],
        username: username.into(),
    };
    AccountConfig {
        incoming: server(Protocol::Imap, 143),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, 587),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "User".into(),
            email: EMAIL.into(),
        },
        source,
        display_name: "example.invalid".into(),
        domains: vec!["example.invalid".into()],
    }
}

fn accepting(username: &str) -> Credentials {
    Credentials {
        username: username.into(),
        password: "password".into(),
    }
}

struct Fakes {
    imap: FakeServer,
    smtp: FakeServer,
    dialer: MapDialer,
}

async fn fakes(imap: FakeImap, smtp: FakeSmtp) -> Fakes {
    let imap = imap.start().await.unwrap();
    let smtp = smtp.start().await.unwrap();
    let dialer = MapDialer::new()
        .route(HOST, 143, imap.addr())
        .route(HOST, 993, imap.addr())
        .route(HOST, 587, smtp.addr());
    Fakes { imap, smtp, dialer }
}

async fn imap_accepting(username: &str) -> Fakes {
    let imap = FakeImap {
        accepted: accepting(username),
        ..FakeImap::default()
    };
    let smtp = FakeSmtp {
        accepted: accepting(username),
        ..FakeSmtp::default()
    };
    fakes(imap, smtp).await
}

/// The logins a fake saw as `username:method`, one per attempt, from its
/// command log and the user names it recorded.
fn attempts(server: &FakeServer) -> Vec<String> {
    let methods = server.commands().into_iter().filter_map(|command| {
        let mechanism = command
            .strip_prefix("AUTHENTICATE ")
            .or_else(|| command.strip_prefix("AUTH "))
            .or((command == "LOGIN").then_some("LOGIN"))?;
        Some(match mechanism {
            "CRAM-MD5" => AuthMethod::CramMd5,
            _ => AuthMethod::Password,
        })
    });
    let mut attempts: Vec<String> = server
        .usernames()
        .iter()
        .zip(methods)
        .map(|(username, method)| attempt(username, method))
        .collect();
    attempts.dedup();
    attempts
}

async fn verify(fakes: &Fakes, config: AccountConfig) -> Result<AccountConfig, VerifyFailure> {
    let verifier = ConfigVerifier::new(&fakes.dialer, Pins::default());
    verifier
        .verify(config, &Secret::new("password".into()))
        .await
}

// ANCHOR: guess_config_logon_order
// Ported from test_configVerifier.js test_guessConfigLogonOrder
#[tokio::test]
async fn test_guess_config_logon_order() {
    let fakes = imap_accepting("nobody").await;
    let failure = verify(&fakes, config(ConfigSource::Guess, EMAIL))
        .await
        .unwrap_err();
    assert_eq!(failure.role, ServerRole::Incoming);
    assert!(matches!(failure.error, VerifyError::AuthFailed));
    assert_eq!(
        attempts(&fakes.imap),
        [
            "user@example.invalid:cram-md5",
            "user:cram-md5",
            "user:password",
            "user@example.invalid:password",
        ]
    );
    assert_eq!(fakes.smtp.commands(), Vec::<String>::new());
}
// ANCHOR_END: guess_config_logon_order

// Ported from test_configVerifier.js test_localPartConfigLogonOrder
#[tokio::test]
async fn test_local_part_config_logon_order() {
    let fakes = imap_accepting("nobody").await;
    let failure = verify(&fakes, config(ConfigSource::User, "user"))
        .await
        .unwrap_err();
    assert!(matches!(failure.error, VerifyError::AuthFailed));
    assert_eq!(
        attempts(&fakes.imap),
        [
            "user:cram-md5",
            "user@example.invalid:cram-md5",
            "user:password",
            "user@example.invalid:password",
        ]
    );
    let connections = fakes.imap.commands();
    let capabilities = connections.iter().filter(|c| *c == "CAPABILITY");
    assert_eq!(capabilities.count(), 4, "one connection per attempt");
}

#[tokio::test]
async fn smtp_signs_in_with_the_username_that_worked() {
    let fakes = imap_accepting("user").await;
    let verified = verify(&fakes, config(ConfigSource::Guess, EMAIL))
        .await
        .unwrap();
    assert_eq!(verified.incoming.username, "user");
    assert_eq!(verified.outgoing.username, "user");
    assert_eq!(verified.incoming.auth, AuthMethod::CramMd5);
    assert_eq!(attempts(&fakes.smtp), ["user:cram-md5"]);
}

#[tokio::test]
async fn outgoing_switches_method_with_incoming() {
    let imap = FakeImap {
        accepted: accepting("user"),
        mechanisms: vec!["PLAIN".into()],
        ..FakeImap::default()
    };
    let smtp = FakeSmtp {
        accepted: accepting("user"),
        ..FakeSmtp::default()
    };
    let fakes = fakes(imap, smtp).await;
    let verified = verify(&fakes, config(ConfigSource::User, "user"))
        .await
        .unwrap();
    assert_eq!(verified.incoming.auth, AuthMethod::Password);
    assert_eq!(verified.outgoing.auth, AuthMethod::Password);
    assert_eq!(attempts(&fakes.smtp), ["user:password"]);
}

#[tokio::test]
async fn a_refused_smtp_login_tries_the_outgoing_alternatives() {
    let smtp = FakeSmtp {
        accepted: accepting("nobody"),
        ..FakeSmtp::default()
    };
    let fakes = fakes(FakeImap::default(), smtp).await;
    let mut config = config(ConfigSource::User, "user");
    config.incoming.auth = AuthMethod::Password;
    config.outgoing.auth = AuthMethod::Password;
    config.outgoing.auth_alternatives = vec![AuthMethod::CramMd5];
    let failure = verify(&fakes, config).await.unwrap_err();
    assert_eq!(failure.role, ServerRole::Outgoing);
    assert!(matches!(failure.error, VerifyError::AuthFailed));
    assert_eq!(attempts(&fakes.smtp), ["user:password", "user:cram-md5"]);
}

#[tokio::test]
async fn a_certificate_problem_stops_at_once() {
    let fakes = fakes(FakeImap::with_tls(TlsMode::Implicit), FakeSmtp::default()).await;
    let mut config = config(ConfigSource::User, "user");
    config.incoming.security = Security::Tls;
    config.incoming.port = 993;
    config.incoming.auth = AuthMethod::Password;
    config.outgoing.auth = AuthMethod::Password;
    let failure = verify(&fakes, config.clone()).await.unwrap_err();
    let VerifyError::Cert(problem) = failure.error else {
        panic!("expected a certificate problem, got {failure:?}");
    };
    assert_eq!(failure.role, ServerRole::Incoming);
    assert_eq!(fakes.imap.commands(), Vec::<String>::new());
    let pins = Pins {
        incoming: Some(problem.sha256),
        outgoing: None,
    };
    let verifier = ConfigVerifier::new(&fakes.dialer, pins);
    let password = Secret::new("password".into());
    verifier.verify(config, &password).await.unwrap();
}
