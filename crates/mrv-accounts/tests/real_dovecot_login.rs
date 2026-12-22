//! IMAP and SMTP logins against a real Dovecot (`just dovecot-up`,
//! `tools/docker/dovecot/`), with its self-signed certificate pinned the
//! way a user trusts it: verify, read the fingerprint from the refusal,
//! pin it, verify again. Runs only in the `integration` nextest profile.
#![allow(clippy::unwrap_used)]

use mrv_accounts::{
    AccountConfig, ConfigSource, ConfigVerifier, IdentityDraft, Pins, Secret, ServerConfig,
    VerifyError, verify_imap, verify_smtp,
};
use mrv_net::{CertProblemKind, Fingerprint, TcpDialer, TlsPolicy};
use mrv_types::{AuthMethod, Protocol, Security};

const HOST: &str = "127.0.0.1";
const USER: &str = "alice@mrv.test";
/// The throwaway password in `tools/docker/dovecot/users`.
const PASSWORD: &str = "alice-local-test-password";

fn imap() -> ServerConfig {
    ServerConfig {
        protocol: Protocol::Imap,
        host: HOST.into(),
        port: 10993,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: USER.into(),
    }
}

fn smtp() -> ServerConfig {
    ServerConfig {
        protocol: Protocol::Smtp,
        port: 10587,
        security: Security::StartTls,
        ..imap()
    }
}

fn secret(text: &str) -> Secret {
    Secret::new(text.into())
}

/// The certificate's fingerprint, from the refusal an unpinned login gets.
fn refused_fingerprint(result: &Result<(), VerifyError>) -> Fingerprint {
    let Err(VerifyError::Cert(problem)) = result else {
        panic!("Dovecot's self-signed certificate should be refused: {result:?}");
    };
    assert_eq!(problem.kind, CertProblemKind::Untrusted);
    problem.sha256
}

#[tokio::test]
async fn real_dovecot_imap_login() {
    let server = imap();
    let refused = verify_imap(&TcpDialer, &server, &secret(PASSWORD), TlsPolicy::Verify).await;
    let pinned = TlsPolicy::Pinned {
        sha256: refused_fingerprint(&refused),
    };
    verify_imap(&TcpDialer, &server, &secret(PASSWORD), pinned)
        .await
        .unwrap();
    let wrong = verify_imap(&TcpDialer, &server, &secret("wrong"), pinned).await;
    assert!(matches!(wrong, Err(VerifyError::AuthFailed)), "{wrong:?}");
}

#[tokio::test]
async fn real_dovecot_smtp_login() {
    let server = smtp();
    let refused = verify_smtp(&TcpDialer, &server, &secret(PASSWORD), TlsPolicy::Verify).await;
    let pinned = TlsPolicy::Pinned {
        sha256: refused_fingerprint(&refused),
    };
    verify_smtp(&TcpDialer, &server, &secret(PASSWORD), pinned)
        .await
        .unwrap();
    let wrong = verify_smtp(&TcpDialer, &server, &secret("wrong"), pinned).await;
    assert!(matches!(wrong, Err(VerifyError::AuthFailed)), "{wrong:?}");
}

#[tokio::test]
async fn real_dovecot_whole_config() {
    let refused = verify_imap(&TcpDialer, &imap(), &secret(PASSWORD), TlsPolicy::Verify).await;
    let sha256 = refused_fingerprint(&refused);
    let config = AccountConfig {
        incoming: imap(),
        incoming_alternatives: vec![],
        outgoing: smtp(),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Alice".into(),
            email: USER.into(),
        },
        source: ConfigSource::User,
        display_name: "mrv.test".into(),
        domains: vec!["mrv.test".into()],
    };
    let pins = Pins {
        incoming: Some(sha256),
        outgoing: Some(sha256),
    };
    let verified = ConfigVerifier::new(TcpDialer, pins)
        .verify(config.clone(), &secret(PASSWORD))
        .await
        .unwrap();
    assert_eq!(verified, config);
}

// SSL/TLS chosen for the STARTTLS submission port (the user's manual test).
#[tokio::test]
async fn real_dovecot_ssl_tls_on_the_submission_port_is_not_tls() {
    let server = ServerConfig {
        security: Security::Tls,
        ..smtp()
    };
    let result = verify_smtp(&TcpDialer, &server, &secret(PASSWORD), TlsPolicy::Verify).await;
    assert!(matches!(result, Err(VerifyError::NotTls)), "{result:?}");
}
