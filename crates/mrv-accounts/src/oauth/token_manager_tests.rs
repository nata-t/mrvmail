use std::sync::Arc;
use std::time::Duration;

use mrv_store::Store;
use mrv_testkit::fake_oauth::{FakeOAuth, FakeOAuthOptions};
use mrv_types::AccountId;

use super::*;
use crate::MemoryStore;
use crate::oauth::{ClientCredentials, Endpoints, RedirectHost};

const SCOPE: &str = "test_mail";
const HOUR: Duration = Duration::from_secs(3600);

struct Harness {
    _dir: tempfile::TempDir,
    server: FakeOAuth,
    store: TokenStore,
    manager: Arc<TokenManager>,
}

fn grant_key() -> GrantKey {
    GrantKey {
        account: AccountId(1),
        issuer: "issuer.test".into(),
        username: "ann@example.com".into(),
    }
}

fn flow_request(server: &FakeOAuth) -> FlowRequest {
    FlowRequest {
        endpoints: Endpoints {
            id: "issuer.test".into(),
            auth_endpoint: server.auth_endpoint(),
            token_endpoint: server.token_endpoint(),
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

/// A manager whose stored grant the fake server accepts.
async fn harness(options: FakeOAuthOptions) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let store = TokenStore::new(db, Arc::new(MemoryStore::new()));
    let server = FakeOAuth::start(options).await.unwrap();
    let refresh_token = Secret::new(server.grant(SCOPE));
    store
        .save(&grant_key(), Some(&refresh_token), &ScopeSet::parse(SCOPE))
        .await
        .unwrap();
    let http = HttpClient::new().unwrap();
    let manager = Arc::new(TokenManager::new(
        grant_key(),
        flow_request(&server),
        http,
        store.clone(),
    ));
    Harness {
        _dir: dir,
        server,
        store,
        manager,
    }
}

fn refreshes(h: &Harness) -> u32 {
    h.server.token_requests().1
}

/// Moves the clock on without letting timers fire during network calls.
async fn jump(by: Duration) {
    tokio::time::pause();
    tokio::time::advance(by).await;
    tokio::time::resume();
}

#[tokio::test]
async fn the_first_call_refreshes_and_later_calls_use_the_cache() {
    let h = harness(FakeOAuthOptions::default()).await;
    let first = h.manager.access_token().await.unwrap();
    assert!(h.server.registry().validate_token(first.0.expose(), SCOPE));
    let second = h.manager.access_token().await.unwrap();
    assert_eq!(first.0.expose(), second.0.expose());
    assert_eq!(refreshes(&h), 1);
}

#[tokio::test]
async fn a_token_counts_as_expired_30_seconds_early() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    jump(Duration::from_secs(3600 - 30 - 2)).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 1, "still outside the grace time");
    jump(Duration::from_secs(3)).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 2, "inside the grace time");
}

#[tokio::test]
async fn a_token_without_expiry_is_never_refreshed() {
    let options = FakeOAuthOptions {
        expires_in: None,
        ..FakeOAuthOptions::default()
    };
    let h = harness(options).await;
    h.manager.access_token().await.unwrap();
    jump(HOUR * 24 * 365).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 1);
    assert!(h.manager.expires_at().await.is_none());
}

#[tokio::test]
async fn concurrent_callers_share_one_refresh() {
    let h = harness(FakeOAuthOptions::default()).await;
    let calls: Vec<_> = (0..5)
        .map(|_| {
            let manager = Arc::clone(&h.manager);
            tokio::spawn(async move { manager.access_token().await.unwrap().0.expose().to_owned() })
        })
        .collect();
    let mut tokens = Vec::new();
    for call in calls {
        tokens.push(call.await.unwrap());
    }
    tokens.dedup();
    assert_eq!(tokens.len(), 1);
    assert_eq!(refreshes(&h), 1);
}

#[tokio::test]
async fn a_rotated_refresh_token_is_saved() {
    let options = FakeOAuthOptions {
        rotate_tokens: true,
        ..FakeOAuthOptions::default()
    };
    let h = harness(options).await;
    h.manager.access_token().await.unwrap();
    let stored = h
        .store
        .load(&grant_key(), &ScopeSet::parse(SCOPE))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        h.server.valid_refresh_tokens(),
        [stored.refresh_token.expose().to_owned()]
    );
}

#[tokio::test]
async fn an_invalidated_token_is_refreshed_on_the_next_call() {
    let h = harness(FakeOAuthOptions::default()).await;
    let first = h.manager.access_token().await.unwrap();
    h.manager.invalidate_access_token().await;
    let second = h.manager.access_token().await.unwrap();
    assert_ne!(first.0.expose(), second.0.expose());
    assert_eq!(refreshes(&h), 2);
}

#[tokio::test]
async fn no_stored_grant_means_sign_in_first() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.store.clear(&grant_key()).await.unwrap();
    assert!(matches!(
        h.manager.access_token().await,
        Err(OAuthError::NoGrant)
    ));
    assert_eq!(refreshes(&h), 0);
}

#[tokio::test]
async fn adopted_tokens_are_saved_and_used_without_a_refresh() {
    let h = harness(FakeOAuthOptions::default()).await;
    let tokens = TokenSet {
        access_token: Secret::new("from-sign-in".into()),
        refresh_token: Some(Secret::new("new-refresh".into())),
        expires_in: Some(3600),
        scope: ScopeSet::parse(SCOPE),
    };
    h.manager.adopt(tokens).await.unwrap();
    assert_eq!(
        h.manager.access_token().await.unwrap().0.expose(),
        "from-sign-in"
    );
    let stored = h
        .store
        .load(&grant_key(), &ScopeSet::parse(SCOPE))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.refresh_token.expose(), "new-refresh");
    assert_eq!(refreshes(&h), 0);
}
