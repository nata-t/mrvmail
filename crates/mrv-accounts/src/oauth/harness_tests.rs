//! A token manager whose stored grant a fake server accepts, for the
//! token manager and refresher tests.
use std::sync::Arc;
use std::time::Duration;

use mrv_store::Store;
use mrv_testkit::fake_oauth::{FakeOAuth, FakeOAuthOptions};
use mrv_types::AccountId;

use super::{FlowRequest, GrantKey, ScopeSet, TokenManager, TokenStore};
use crate::MemoryStore;
use crate::Secret;
use crate::oauth::{ClientCredentials, Endpoints, RedirectHost};
use mrv_net::HttpClient;

pub(crate) const SCOPE: &str = "test_mail";
pub(crate) const HOUR: Duration = Duration::from_secs(3600);

pub(crate) struct Harness {
    pub _dir: tempfile::TempDir,
    pub server: FakeOAuth,
    pub store: TokenStore,
    pub manager: Arc<TokenManager>,
}

pub(crate) fn grant_key() -> GrantKey {
    GrantKey {
        account: AccountId(1),
        issuer: "issuer.test".into(),
        username: "ann@example.com".into(),
    }
}

pub(crate) fn flow_request(server: &FakeOAuth) -> FlowRequest {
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
pub(crate) async fn harness(options: FakeOAuthOptions) -> Harness {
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

pub(crate) fn refreshes(h: &Harness) -> u32 {
    h.server.token_requests().1
}

/// Moves the clock on without letting timers fire during network calls.
pub(crate) async fn jump(by: Duration) {
    tokio::time::pause();
    tokio::time::advance(by).await;
    tokio::time::resume();
}
