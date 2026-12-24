use std::sync::Arc;
use std::time::Duration;

use mrv_net::{HttpClient, Url};
use mrv_testkit::fake_oauth::{FakeOAuth, FakeOAuthOptions};
use mrv_types::{AccountId, AuthMethod, CancelToken, Protocol, Security};

use crate::oauth::{BrowserOpener, Endpoints, OAuthFlow, RedirectHost, ScopeSet};
use crate::service::shared_tests::{Harness, harness};
use crate::{
    AccountConfig, AccountsError, ClientIds, ConfigSource, GrantKey, IdentityDraft, NewAccount,
    OAuthContext, OAuthError, ServerConfig,
};

const USER: &str = "ann@gmail.com";

/// Approves at once, as a user clicking Allow.
struct Approve;

impl BrowserOpener for Approve {
    fn open(&self, url: &Url) -> Result<(), String> {
        let url = url.clone();
        tokio::spawn(async move {
            let _ = reqwest::get(url).await;
        });
        Ok(())
    }
}

fn gmail(protocol: Protocol, host: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port: 993,
        security: Security::Tls,
        auth: AuthMethod::OAuth2,
        auth_alternatives: vec![],
        username: USER.into(),
    }
}

fn with_google(h: Harness, oauth: &FakeOAuth, browser: Option<Arc<dyn BrowserOpener>>) -> Harness {
    let endpoints = Endpoints {
        id: "accounts.google.com".into(),
        auth_endpoint: oauth.auth_endpoint(),
        token_endpoint: oauth.token_endpoint(),
        issuer_identifier: None,
        redirect_host: RedirectHost::Loopback127,
    };
    let ids = ClientIds::from_lookup(|name| {
        (name == "MRV_GOOGLE_CLIENT_ID").then(|| "test_client_id".to_owned())
    });
    let http = HttpClient::new().unwrap();
    let mut context = OAuthContext::new(ids, http.clone())
        .with_endpoints("accounts.google.com", endpoints)
        .with_flow(OAuthFlow::with_cooldown(http, Duration::ZERO));
    if let Some(browser) = browser {
        context = context.with_browser(browser);
    }
    let service = h.service.clone().with_oauth(context);
    Harness { service, ..h }
}

async fn gmail_account(h: &Harness) -> AccountId {
    let config = AccountConfig {
        incoming: gmail(Protocol::Imap, "imap.gmail.com"),
        incoming_alternatives: vec![],
        outgoing: gmail(Protocol::Smtp, "smtp.gmail.com"),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Ann".into(),
            email: USER.into(),
        },
        source: ConfigSource::User,
        display_name: "Gmail".into(),
        domains: vec!["gmail.com".into()],
    };
    h.service
        .create_account(NewAccount { config })
        .await
        .unwrap()
}

#[tokio::test]
async fn signing_in_again_stores_a_new_grant_and_clears_the_mark() {
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let h = with_google(harness(), &oauth, Some(Arc::new(Approve)));
    let id = gmail_account(&h).await;
    h.service.token_store().mark_needs_auth(id).await.unwrap();
    assert_eq!(h.service.accounts_needing_auth().await.unwrap(), [id]);
    h.service.reauth(id, &CancelToken::new()).await.unwrap();
    assert_eq!(h.service.accounts_needing_auth().await.unwrap(), []);
    let key = GrantKey {
        account: id,
        issuer: "accounts.google.com".into(),
        username: USER.into(),
    };
    let grant = h
        .service
        .token_store()
        .load(&key, &ScopeSet::parse("https://mail.google.com/"))
        .await
        .unwrap();
    assert!(grant.is_some());
    assert_eq!(h.events.count(), 2, "created, then signed in again");
}

#[tokio::test]
async fn without_a_browser_signing_in_again_says_so() {
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let h = with_google(harness(), &oauth, None);
    let id = gmail_account(&h).await;
    let error = h.service.reauth(id, &CancelToken::new()).await.unwrap_err();
    assert!(
        matches!(error, AccountsError::OAuth(OAuthError::Browser(_))),
        "{error:?}"
    );
}
