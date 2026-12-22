//! The whole account setup against local stand-ins: a wiremock ISPDB,
//! the auth-only fake servers reached through a `MapDialer`, a temporary
//! database and the in-memory keychain (6.5.6).
#![allow(clippy::unwrap_used)]

mod setup_support;

use mrv_accounts::{
    AccountConfig, AccountsError, ConfigSource, CredentialKey, CredentialStore, IdentityDraft,
    ServerConfig, VerifyError,
};
use mrv_net::Fingerprint;
use mrv_net::testing::MapDialer;
use mrv_store::{SettingScope, get_setting, list_servers};
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{FakeCert, TlsMode};
use mrv_types::{AuthMethod, CertIssue, Protocol, Security, ServerRole, SetupFailure, SetupStage};
use setup_support::{Harness, alice, harness, password, plain_fakes};

#[tokio::test]
async fn discover_verify_finish_saves_rows_and_the_keychain_entry() {
    let h = plain_fakes("flow.test", "imap.flow.test", "smtp.flow.test").await;
    let id = h.setup.start_setup("alice@flow.test", "Alice").unwrap();
    let config = h.setup.wait_for_lookup(id).await.unwrap().unwrap();
    assert_eq!(config.source, ConfigSource::Ispdb);
    assert_eq!(config.incoming.username, "alice@flow.test");
    h.setup
        .verify_setup(id, None, password("password"))
        .await
        .unwrap();
    let account = h.setup.finish_setup(id).await.unwrap();
    assert_eq!(
        h.events.stages(id),
        [
            SetupStage::LookingUp,
            SetupStage::Found,
            SetupStage::Verifying,
            SetupStage::Verified
        ]
    );
    let servers = h
        .store
        .readers()
        .read(move |c| list_servers(c, account))
        .await
        .unwrap();
    assert_eq!(servers.len(), 2);
    assert!(servers.iter().all(|server| server.credential_ref.is_some()));
    let key = CredentialKey::for_server(Protocol::Imap, "alice@flow.test", "imap.flow.test", 143);
    assert_eq!(h.keychain.get(&key).unwrap(), Some(password("password")));
    let again = h.setup.finish_setup(id).await;
    assert!(matches!(again, Err(AccountsError::UnknownSetup(_))));
}

#[tokio::test]
async fn nothing_published_falls_back_to_guessing() {
    let h = plain_fakes("guess.test", "mail.guess.test", "mail.guess.test").await;
    let id = h.setup.start_setup("alice@guess.test", "Alice").unwrap();
    let config = h.setup.wait_for_lookup(id).await.unwrap().unwrap();
    assert_eq!(config.source, ConfigSource::Guess);
    assert_eq!(
        (config.incoming.host.as_str(), config.incoming.port),
        ("mail.guess.test", 143)
    );
    assert_eq!(config.outgoing.username, "alice@guess.test");
    let stages = h.events.stages(id);
    let first_try = SetupStage::Guessing {
        host: "imap.guess.test".into(),
        port: 993,
    };
    assert!(stages.contains(&first_try), "{stages:?}");
    assert_eq!(stages.last(), Some(&SetupStage::Found));
    h.setup
        .verify_setup(id, None, password("password"))
        .await
        .unwrap();
}

#[tokio::test]
async fn no_server_anywhere_is_not_found() {
    let h = harness(MapDialer::new(), vec![]).await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    assert_eq!(h.setup.wait_for_lookup(id).await.unwrap(), None);
    assert_eq!(h.events.last(id), SetupStage::NotFound);
    let result = h.setup.verify_setup(id, None, password("p")).await;
    assert!(matches!(result, Err(AccountsError::IncompleteConfig)));
}

/// What the manual form sends for a re-test: hosts typed, ports on "detect".
fn typed_hosts(imap_host: &str, smtp_host: &str) -> AccountConfig {
    let server = |protocol, host: &str| ServerConfig {
        protocol,
        host: host.into(),
        port: 0,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: "alice@nothing.test".into(),
    };
    AccountConfig {
        incoming: server(Protocol::Imap, imap_host),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, smtp_host),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Alice".into(),
            email: "alice@nothing.test".into(),
        },
        source: ConfigSource::User,
        display_name: "nothing.test".into(),
        domains: vec!["nothing.test".into()],
    }
}

#[tokio::test]
async fn a_retest_guesses_from_the_typed_hosts() {
    let h = plain_fakes("nothing.test", "in.nothing.test", "out.nothing.test").await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    assert_eq!(h.setup.wait_for_lookup(id).await.unwrap(), None);
    let typed = typed_hosts("in.nothing.test", "out.nothing.test");
    h.setup.retest_setup(id, typed).unwrap();
    let config = h.setup.wait_for_lookup(id).await.unwrap().unwrap();
    assert_eq!(config.source, ConfigSource::Guess);
    let ports = (config.incoming.port, config.outgoing.port);
    assert_eq!(ports, (143, 587));
    assert_eq!(h.events.last(id), SetupStage::Found);
    h.setup
        .verify_setup(id, None, password("password"))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_retest_that_finds_nothing_keeps_the_typed_config() {
    let h = harness(MapDialer::new(), vec![]).await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    h.setup.wait_for_lookup(id).await.unwrap();
    let typed = typed_hosts("in.nothing.test", "out.nothing.test");
    h.setup.retest_setup(id, typed.clone()).unwrap();
    assert_eq!(h.setup.wait_for_lookup(id).await.unwrap(), Some(typed));
    assert_eq!(h.events.last(id), SetupStage::NotFound);
}

#[tokio::test]
async fn a_wrong_password_fails_and_saves_nothing() {
    let h = plain_fakes("flow.test", "imap.flow.test", "smtp.flow.test").await;
    let id = h.setup.start_setup("alice@flow.test", "Alice").unwrap();
    h.setup.wait_for_lookup(id).await.unwrap();
    let result = h.setup.verify_setup(id, None, password("wrong")).await;
    let Err(AccountsError::Verify(failure)) = result else {
        panic!("expected a failed login, got {result:?}");
    };
    assert!(matches!(failure.error, VerifyError::AuthFailed));
    let failed = SetupStage::Failed {
        role: ServerRole::Incoming,
        failure: SetupFailure::AuthFailed,
    };
    assert_eq!(h.events.last(id), failed);
    let finish = h.setup.finish_setup(id).await;
    assert!(matches!(finish, Err(AccountsError::NotVerified)));
}

// The user's manual test: outgoing SSL/TLS on a port that speaks plain SMTP.
#[tokio::test]
async fn ssl_tls_on_a_plain_port_names_the_server_and_port() {
    let h = plain_fakes("flow.test", "imap.flow.test", "smtp.flow.test").await;
    let id = h.setup.start_setup("alice@flow.test", "Alice").unwrap();
    let mut config = h.setup.wait_for_lookup(id).await.unwrap().unwrap();
    config.outgoing.security = Security::Tls;
    let result = h
        .setup
        .verify_setup(id, Some(config), password("password"))
        .await;
    assert!(
        matches!(result, Err(AccountsError::Verify(_))),
        "{result:?}"
    );
    let failed = SetupStage::Failed {
        role: ServerRole::Outgoing,
        failure: SetupFailure::NoTlsOnPort { port: 587 },
    };
    assert_eq!(h.events.last(id), failed);
}

#[tokio::test]
async fn cancelling_forgets_the_setup() {
    let h = harness(MapDialer::new(), vec![]).await;
    let id = h.setup.start_setup("alice@nothing.test", "Alice").unwrap();
    h.setup.cancel_setup(id).unwrap();
    let config = h.setup.config(id);
    assert!(matches!(config, Err(AccountsError::UnknownSetup(_))));
    assert!(h.setup.start_setup("not an address", "Alice").is_err());
}

/// Implicit-TLS fakes for `cert.test` sharing one self-signed certificate.
async fn self_signed_fakes() -> (Harness, Fingerprint) {
    let cert = FakeCert::self_signed(&["imap.cert.test", "smtp.cert.test"]).unwrap();
    let imap = FakeImap {
        tls: TlsMode::Implicit,
        cert: Some(cert.clone()),
        accepted: alice("cert.test"),
        ..FakeImap::default()
    };
    let smtp = FakeSmtp {
        tls: TlsMode::Implicit,
        cert: Some(cert.clone()),
        accepted: alice("cert.test"),
        ..FakeSmtp::default()
    };
    let (imap, smtp) = (imap.start().await.unwrap(), smtp.start().await.unwrap());
    let dialer = MapDialer::new()
        .route("imap.cert.test", 993, imap.addr())
        .route("smtp.cert.test", 465, smtp.addr());
    (
        harness(dialer, vec![imap, smtp]).await,
        Fingerprint(cert.sha256()),
    )
}

fn certificate(host: &str, port: u16, sha256: Fingerprint) -> SetupFailure {
    SetupFailure::Certificate {
        host: host.into(),
        port,
        issue: CertIssue::Untrusted,
        sha256: sha256.to_string(),
        overridable: true,
    }
}

#[tokio::test]
async fn a_self_signed_certificate_is_trusted_per_server_then_saved() {
    let (h, sha256) = self_signed_fakes().await;
    let id = h.setup.start_setup("alice@cert.test", "Alice").unwrap();
    h.setup.wait_for_lookup(id).await.unwrap().unwrap();
    let secret = || password("password");
    assert!(h.setup.verify_setup(id, None, secret()).await.is_err());
    let incoming = SetupStage::Failed {
        role: ServerRole::Incoming,
        failure: certificate("imap.cert.test", 993, sha256),
    };
    assert_eq!(h.events.last(id), incoming);
    let wrong = h.setup.trust_certificate(id, Fingerprint([7; 32]));
    assert!(matches!(wrong, Err(AccountsError::UntrustableCertificate)));
    h.setup.trust_certificate(id, sha256).unwrap();
    assert!(h.setup.verify_setup(id, None, secret()).await.is_err());
    let outgoing = SetupStage::Failed {
        role: ServerRole::Outgoing,
        failure: certificate("smtp.cert.test", 465, sha256),
    };
    assert_eq!(h.events.last(id), outgoing);
    h.setup.trust_certificate(id, sha256).unwrap();
    h.setup.verify_setup(id, None, secret()).await.unwrap();
    assert_eq!(h.events.last(id), SetupStage::Verified);
    let account = h.setup.finish_setup(id).await.unwrap();
    for role in ["incoming", "outgoing"] {
        let key = format!("tls.{role}.pinned_sha256");
        let scope = SettingScope::Account(account);
        let saved = h
            .store
            .readers()
            .read(move |c| get_setting(c, &scope, &key));
        assert_eq!(saved.await.unwrap(), Some(format!("\"{sha256}\"")));
    }
}
