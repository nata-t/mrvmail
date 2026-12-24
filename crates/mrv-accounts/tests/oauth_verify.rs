//! IMAP and SMTP logins with `OAuth2` tokens against the fake servers, and
//! the recovery after a refused token (`SmtpClient._oAuthRecoveryStep`).
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_accounts::{
    ClientCredentials, Credential, Endpoints, FlowRequest, GrantKey, MemoryStore, OAuthError,
    RedirectHost, ScopeSet, Secret, ServerConfig, TokenManager, TokenStore, VerifyError,
    verify_login,
};
use mrv_net::testing::MapDialer;
use mrv_net::{HttpClient, TlsPolicy};
use mrv_store::Store;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::OAuth2;
use mrv_testkit::fake_oauth::{FakeOAuth, FakeOAuthOptions};
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{FakeServer, OAuthLogins};
use mrv_types::{AccountId, AuthMethod, Protocol, Security, ServerRole};

const SCOPE: &str = "test_mail";
const HOST: &str = "mail.test";

struct World {
    _dir: tempfile::TempDir,
    oauth: FakeOAuth,
    store: TokenStore,
    manager: Arc<TokenManager>,
}

fn flow_request(oauth: &FakeOAuth) -> FlowRequest {
    FlowRequest {
        endpoints: Endpoints {
            id: "issuer.test".into(),
            auth_endpoint: oauth.auth_endpoint(),
            token_endpoint: oauth.token_endpoint(),
            issuer_identifier: None,
            redirect_host: RedirectHost::Loopback127,
        },
        client: ClientCredentials {
            client_id: "test_client_id".into(),
            client_secret: None,
        },
        scope: ScopeSet::parse(SCOPE),
        login_hint: None,
    }
}

/// A token manager with a stored grant the fake authorization server accepts.
async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let store = TokenStore::new(db, Arc::new(MemoryStore::new()));
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let key = GrantKey {
        account: AccountId(1),
        issuer: "issuer.test".into(),
        username: "user".into(),
    };
    let grant = Secret::new(oauth.grant(SCOPE));
    store
        .save(&key, Some(&grant), &ScopeSet::parse(SCOPE))
        .await
        .unwrap();
    let request = flow_request(&oauth);
    let manager = Arc::new(TokenManager::new(
        key,
        request,
        HttpClient::new().unwrap(),
        store.clone(),
    ));
    World {
        _dir: dir,
        oauth,
        store,
        manager,
    }
}

fn logins(world: &World, scope: &str) -> OAuthLogins {
    OAuthLogins {
        registry: world.oauth.registry(),
        scope: scope.into(),
    }
}

fn mechanisms(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn server(protocol: Protocol) -> ServerConfig {
    ServerConfig {
        protocol,
        host: HOST.into(),
        port: 1,
        security: Security::None,
        auth: AuthMethod::OAuth2,
        auth_alternatives: vec![],
        username: "user".into(),
    }
}

async fn login(fake: &FakeServer, world: &World, role: ServerRole) -> Result<(), VerifyError> {
    let dialer = MapDialer::new().route(HOST, 1, fake.addr());
    let protocol = if role == ServerRole::Incoming {
        Protocol::Imap
    } else {
        Protocol::Smtp
    };
    let credential = Credential::OAuth(world.manager.clone());
    verify_login(
        &dialer,
        (role, &server(protocol)),
        &credential,
        TlsPolicy::Verify,
    )
    .await
}

async fn imap(world: &World, names: &[&str], scope: &str) -> FakeServer {
    let options = FakeImap {
        mechanisms: mechanisms(names),
        ..FakeImap::default()
    }
    .extension(OAuth2::new(logins(world, scope)));
    options.start().await.unwrap()
}

async fn smtp(world: &World, names: &[&str], scope: &str) -> FakeServer {
    let options = FakeSmtp {
        mechanisms: mechanisms(names),
        oauth: Some(logins(world, scope)),
        ..FakeSmtp::default()
    };
    options.start().await.unwrap()
}

#[tokio::test]
async fn imap_prefers_oauthbearer_and_sends_it_inline() {
    let world = world().await;
    let fake = imap(&world, &["XOAUTH2", "OAUTHBEARER"], SCOPE).await;
    login(&fake, &world, ServerRole::Incoming).await.unwrap();
    assert!(
        fake.commands()
            .contains(&"AUTHENTICATE OAUTHBEARER".to_owned()),
        "{:?}",
        fake.commands()
    );
}

#[tokio::test]
async fn imap_uses_xoauth2_when_that_is_all_there_is() {
    let world = world().await;
    let fake = imap(&world, &["PLAIN", "XOAUTH2"], SCOPE).await;
    login(&fake, &world, ServerRole::Incoming).await.unwrap();
    assert!(fake.commands().contains(&"AUTHENTICATE XOAUTH2".to_owned()));
}

#[tokio::test]
async fn smtp_signs_in_with_xoauth2() {
    let world = world().await;
    let fake = smtp(&world, &["PLAIN", "XOAUTH2"], SCOPE).await;
    login(&fake, &world, ServerRole::Outgoing).await.unwrap();
    assert!(fake.commands().contains(&"AUTH XOAUTH2".to_owned()));
}

// Recovery step 1: the cached token was revoked early; a fresh one works.
#[tokio::test]
async fn a_refused_token_is_retried_once_with_a_fresh_one() {
    let world = world().await;
    let fake = smtp(&world, &["XOAUTH2"], SCOPE).await;
    let stale = world.manager.access_token().await.unwrap();
    world.oauth.registry().revoke_token(stale.0.expose());
    login(&fake, &world, ServerRole::Outgoing).await.unwrap();
    assert_eq!(
        world.oauth.token_requests().1,
        2,
        "one refresh, then one more"
    );
}

// Recovery ends: SMTP AUTH disabled for the tenant, every token refused.
#[tokio::test]
async fn a_second_refusal_reports_the_server_text() {
    let world = world().await;
    let fake = smtp(&world, &["XOAUTH2"], "smtp_disabled").await;
    let error = login(&fake, &world, ServerRole::Outgoing)
        .await
        .unwrap_err();
    let VerifyError::OAuthRejected { server_text } = error else {
        panic!("expected OAuthRejected, got {error:?}");
    };
    assert!(server_text.starts_with("535"), "{server_text}");
    assert_eq!(world.oauth.token_requests().1, 2);
    let fake = imap(&world, &["OAUTHBEARER"], "smtp_disabled").await;
    let error = login(&fake, &world, ServerRole::Incoming)
        .await
        .unwrap_err();
    assert!(
        matches!(&error, VerifyError::OAuthRejected { server_text } if server_text.contains("AUTHENTICATIONFAILED")),
        "{error:?}"
    );
}

#[tokio::test]
async fn no_stored_grant_asks_for_a_sign_in() {
    let world = world().await;
    world.store.clear(world.manager.key()).await.unwrap();
    let fake = imap(&world, &["XOAUTH2"], SCOPE).await;
    let error = login(&fake, &world, ServerRole::Incoming)
        .await
        .unwrap_err();
    assert!(
        matches!(error, VerifyError::OAuth(OAuthError::NoGrant)),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_password_credential_still_signs_in() {
    let world = world().await;
    let fake = FakeImap::default().start().await.unwrap();
    let dialer = MapDialer::new().route(HOST, 1, fake.addr());
    let mut config = server(Protocol::Imap);
    config.auth = AuthMethod::Password;
    let credential = Credential::Password(Secret::new("password".into()));
    verify_login(
        &dialer,
        (ServerRole::Incoming, &config),
        &credential,
        TlsPolicy::Verify,
    )
    .await
    .unwrap();
    drop(world);
}
