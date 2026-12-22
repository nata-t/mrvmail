//! The setup session against the real Dovecot (`just dovecot-up`), as the
//! user drives it from the manual form: the self-signed certificate is
//! refused and trusted, a wrong "Connection security" fails on the server
//! it belongs to, and the right one saves the account. Runs only in the
//! `integration` nextest profile.
#![allow(clippy::unwrap_used)]

// Only the harness is used here; `setup_flow.rs` uses the rest.
#[allow(dead_code)]
mod setup_support;

use mrv_accounts::{AccountConfig, ConfigSource, IdentityDraft, ServerConfig};
use mrv_net::Fingerprint;
use mrv_net::testing::MapDialer;
use mrv_types::{AuthMethod, Protocol, Security, ServerRole, SetupFailure, SetupStage};
use setup_support::{Harness, harness, password};

const HOST: &str = "127.0.0.1";
const USER: &str = "alice@mrv.test";
/// The throwaway password in `tools/docker/dovecot/users`.
const PASSWORD: &str = "alice-local-test-password";

/// The manual form for Dovecot: IMAPS 10993, submission 10587 with `outgoing`.
fn typed(outgoing: Security) -> AccountConfig {
    let server = |protocol, port, security| ServerConfig {
        protocol,
        host: HOST.into(),
        port,
        security,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: USER.into(),
    };
    AccountConfig {
        incoming: server(Protocol::Imap, 10993, Security::Tls),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, 10587, outgoing),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Alice".into(),
            email: "alice@nothing.test".into(),
        },
        source: ConfigSource::User,
        display_name: "mrv.test".into(),
        domains: vec!["nothing.test".into()],
    }
}

async fn dovecot() -> Harness {
    let dialer = MapDialer::new()
        .route(HOST, 10993, "127.0.0.1:10993".parse().unwrap())
        .route(HOST, 10587, "127.0.0.1:10587".parse().unwrap());
    harness(dialer, vec![]).await
}

#[tokio::test]
async fn real_dovecot_setup_trusts_the_cert_and_names_the_failing_server() {
    let h = dovecot().await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    assert_eq!(h.setup.wait_for_lookup(id).await.unwrap(), None);
    let edited = Some(typed(Security::Tls));
    let refused = h.setup.verify_setup(id, edited, password(PASSWORD)).await;
    assert!(refused.is_err());
    let SetupStage::Failed {
        role: ServerRole::Incoming,
        failure:
            SetupFailure::Certificate {
                sha256,
                overridable: true,
                ..
            },
    } = h.events.last(id)
    else {
        panic!("expected a certificate refusal: {:?}", h.events.last(id));
    };
    let sha256: Fingerprint = sha256.parse().unwrap();
    h.setup.trust_certificate(id, sha256).unwrap();

    // SSL/TLS on the STARTTLS submission port: the user's manual test.
    let wrong = h.setup.verify_setup(id, None, password(PASSWORD)).await;
    assert!(wrong.is_err());
    let not_tls = SetupStage::Failed {
        role: ServerRole::Outgoing,
        failure: SetupFailure::NoTlsOnPort { port: 10587 },
    };
    assert_eq!(h.events.last(id), not_tls);

    let edited = Some(typed(Security::StartTls));
    h.setup
        .verify_setup(id, edited, password(PASSWORD))
        .await
        .unwrap();
    h.setup.finish_setup(id).await.unwrap();
}

// The reverse mistake: STARTTLS on the IMAPS port, which waits for a
// handshake and never greets (about `GREETING_TIMEOUT` of real time).
#[tokio::test]
async fn real_dovecot_starttls_on_the_imaps_port_gets_no_greeting() {
    let h = dovecot().await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    h.setup.wait_for_lookup(id).await.unwrap();
    let mut config = typed(Security::StartTls);
    config.incoming.security = Security::StartTls;
    let result = h
        .setup
        .verify_setup(id, Some(config), password(PASSWORD))
        .await;
    assert!(result.is_err());
    let no_greeting = SetupStage::Failed {
        role: ServerRole::Incoming,
        failure: SetupFailure::NoGreeting { port: 10993 },
    };
    assert_eq!(h.events.last(id), no_greeting);
}
