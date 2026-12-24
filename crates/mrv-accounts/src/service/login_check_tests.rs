use std::sync::Arc;

use mrv_net::HttpClient;
use mrv_testkit::OAuthLogins;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::OAuth2;
use mrv_testkit::fake_oauth::{FakeOAuth, FakeOAuthOptions};
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_types::{AccountId, AuthMethod, Protocol, Security, ServerRole};

use crate::oauth::{ClientCredentials, Endpoints, FlowRequest, GrantKey, RedirectHost, ScopeSet};
use crate::service::shared_tests::{Harness, account, fakes, harness};
use crate::{
    AccountConfig, AccountsError, ClientIds, ConfigSource, IdentityDraft, NewAccount, OAuthContext,
    OAuthError, Secret, ServerConfig, TokenManager, VerifyError,
};

const HOST: &str = "mail.example.test";
const SCOPE: &str = "test_mail";
const USER: &str = "ann@example.test";

#[tokio::test]
async fn a_password_account_signs_in_to_both_servers() {
    let h = harness();
    let id = account(&h, "user").await;
    let (imap, smtp, dialer) = fakes("imap.example.test", "user@example.test").await;
    let dialer = dialer.route("smtp.example.test", 587, smtp.addr()).route(
        "imap.example.test",
        143,
        imap.addr(),
    );
    h.service.check_login(id, &dialer).await.unwrap();
}

#[tokio::test]
async fn a_wrong_saved_password_names_the_incoming_server() {
    let h = harness();
    let id = account(&h, "user").await;
    let (_imap, _smtp, dialer) = fakes("imap.example.test", "someone-else").await;
    let error = h.service.check_login(id, &dialer).await.unwrap_err();
    assert!(
        matches!(&error, AccountsError::Verify(failure)
            if failure.role == ServerRole::Incoming && matches!(failure.error, VerifyError::AuthFailed)),
        "{error:?}"
    );
}

fn oauth_server(protocol: Protocol, port: u16) -> ServerConfig {
    ServerConfig {
        protocol,
        host: HOST.into(),
        port,
        security: Security::None,
        auth: AuthMethod::OAuth2,
        auth_alternatives: vec![],
        username: USER.into(),
    }
}

/// Endpoints and client of the fake provider.
fn fake_request(oauth: &FakeOAuth) -> FlowRequest {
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
        login_hint: Some(USER.into()),
    }
}

/// An `OAuth2` account whose token manager points at a fake provider.
async fn oauth_account(h: &Harness, oauth: &FakeOAuth) -> AccountId {
    let config = AccountConfig {
        incoming: oauth_server(Protocol::Imap, 143),
        incoming_alternatives: vec![],
        outgoing: oauth_server(Protocol::Smtp, 587),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Ann".into(),
            email: USER.into(),
        },
        source: ConfigSource::User,
        display_name: "example.test".into(),
        domains: vec!["example.test".into()],
    };
    let id = h
        .service
        .create_account(NewAccount { config })
        .await
        .unwrap();
    let key = GrantKey {
        account: id,
        issuer: "issuer.test".into(),
        username: USER.into(),
    };
    let grant = Secret::new(oauth.grant(SCOPE));
    let store = h.service.token_store();
    store
        .save(&key, Some(&grant), &ScopeSet::parse(SCOPE))
        .await
        .unwrap();
    let request = fake_request(oauth);
    let manager = TokenManager::new(key, request, HttpClient::new().unwrap(), store);
    let manager = Arc::new(manager.with_events(h.events.clone()));
    h.service.plant_token_manager(id, manager);
    id
}

async fn oauth_fakes(
    oauth: &FakeOAuth,
) -> (
    mrv_testkit::FakeServer,
    mrv_testkit::FakeServer,
    mrv_net::testing::MapDialer,
) {
    let logins = || {
        Some(OAuthLogins {
            registry: oauth.registry(),
            scope: SCOPE.into(),
        })
    };
    let accepted = || mrv_testkit::Credentials {
        username: USER.into(),
        password: String::new(),
    };
    let mechanisms = || vec!["XOAUTH2".to_owned()];
    let imap = FakeImap {
        accepted: accepted(),
        mechanisms: mechanisms(),
        ..FakeImap::default()
    }
    .extension(OAuth2::new(logins().unwrap()));
    let smtp = FakeSmtp {
        accepted: accepted(),
        mechanisms: mechanisms(),
        oauth: logins(),
        ..FakeSmtp::default()
    };
    let (imap, smtp) = (imap.start().await.unwrap(), smtp.start().await.unwrap());
    let dialer = mrv_net::testing::MapDialer::new()
        .route(HOST, 143, imap.addr())
        .route(HOST, 587, smtp.addr());
    (imap, smtp, dialer)
}

fn with_oauth(h: Harness) -> Harness {
    let service = h.service.clone().with_oauth(OAuthContext::new(
        ClientIds::default(),
        HttpClient::new().unwrap(),
    ));
    Harness { service, ..h }
}

#[tokio::test]
async fn an_oauth_account_signs_in_with_its_token() {
    let h = with_oauth(harness());
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let id = oauth_account(&h, &oauth).await;
    let (_imap, _smtp, dialer) = oauth_fakes(&oauth).await;
    h.service.check_login(id, &dialer).await.unwrap();
    assert_eq!(oauth.token_requests().1, 1, "IMAP and SMTP share one token");
}

#[tokio::test]
async fn a_revoked_grant_marks_the_account_and_fails() {
    let h = with_oauth(harness());
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let id = oauth_account(&h, &oauth).await;
    oauth.revoke_grants();
    let (_imap, _smtp, dialer) = oauth_fakes(&oauth).await;
    let error = h.service.check_login(id, &dialer).await.unwrap_err();
    assert!(
        matches!(&error, AccountsError::Verify(failure)
            if matches!(failure.error, VerifyError::OAuth(OAuthError::InvalidGrant))),
        "{error:?}"
    );
    assert!(h.service.token_store().needs_auth(id).await.unwrap());
}

#[tokio::test]
async fn an_oauth_account_without_oauth_support_is_not_configured() {
    let h = harness();
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let id = oauth_account(&h, &oauth).await;
    let (_imap, _smtp, dialer) = oauth_fakes(&oauth).await;
    let error = h.service.check_login(id, &dialer).await.unwrap_err();
    assert!(
        matches!(
            error,
            AccountsError::OAuth(OAuthError::NotConfigured { .. })
        ),
        "{error:?}"
    );
}
