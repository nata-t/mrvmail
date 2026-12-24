//! "Sign in with Google" in the Add Account setup, against a fake
//! authorization server and fake IMAP and SMTP servers that take its tokens.
#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod setup_support;

use std::sync::Arc;
use std::time::Duration;

use mrv_accounts::{
    AccountConfig, BrowserOpener, ClientIds, ConfigSource, Endpoints, IdentityDraft, OAuthContext,
    OAuthFlow, RedirectHost, ScopeSet, ServerConfig,
};
use mrv_net::testing::MapDialer;
use mrv_net::{HttpClient, Url};
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::OAuth2;
use mrv_testkit::fake_oauth::{Decision, FakeOAuth, FakeOAuthOptions};
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{Credentials, FakeServer, OAuthLogins};
use mrv_types::{AuthMethod, OAuthFailure, OAuthProvider, Protocol, Security, SetupId, SetupStage};
use setup_support::{Harness, harness_with};

const USER: &str = "ann@gmail.com";
const MAIL_SCOPE: &str = "https://mail.google.com/";

/// Approves at once: follows the fake server's redirect to the app.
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

/// Never comes back.
struct Ignore;

impl BrowserOpener for Ignore {
    fn open(&self, _url: &Url) -> Result<(), String> {
        Ok(())
    }
}

fn gmail(protocol: Protocol, host: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port: 1,
        security: Security::None,
        auth: AuthMethod::OAuth2,
        auth_alternatives: vec![],
        username: USER.into(),
    }
}

fn config() -> AccountConfig {
    AccountConfig {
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
    }
}

/// Fake IMAP and SMTP servers that take the fake provider's tokens.
async fn mail_fakes(oauth: &FakeOAuth) -> (Vec<FakeServer>, MapDialer) {
    let logins = || {
        Some(OAuthLogins {
            registry: oauth.registry(),
            scope: MAIL_SCOPE.into(),
        })
    };
    let accepted = || Credentials {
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
    let dialer = MapDialer::new()
        .route("imap.gmail.com", 1, imap.addr())
        .route("smtp.gmail.com", 1, smtp.addr());
    (vec![imap, smtp], dialer)
}

/// Google pointed at the fake provider, with a test client and no cooldown.
fn context(oauth: &FakeOAuth, browser: Arc<dyn BrowserOpener>) -> OAuthContext {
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
    OAuthContext::new(ids, http.clone())
        .with_browser(browser)
        .with_endpoints("accounts.google.com", endpoints)
        .with_flow(OAuthFlow::with_cooldown(http, Duration::ZERO))
}

async fn world(browser: Arc<dyn BrowserOpener>) -> (Harness, FakeOAuth) {
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let (servers, dialer) = mail_fakes(&oauth).await;
    let context = context(&oauth, browser);
    (harness_with(dialer, servers, Some(context)).await, oauth)
}

/// The refresh token sits in the keychain and both servers name it.
async fn assert_grant_saved(h: &Harness, oauth: &FakeOAuth, account: mrv_types::AccountId) {
    let store = mrv_accounts::TokenStore::new(Arc::clone(&h.store), h.keychain.clone());
    let key = mrv_accounts::GrantKey {
        account,
        issuer: "accounts.google.com".into(),
        username: USER.into(),
    };
    let scope = ScopeSet::parse(MAIL_SCOPE);
    let grant = store.load(&key, &scope).await.unwrap().unwrap();
    let refresh_token = grant.refresh_token.expose().to_owned();
    assert_eq!(oauth.valid_refresh_tokens(), [refresh_token]);
    let read = move |c: &_| mrv_store::list_servers(c, account);
    let servers = h.store.readers().read(read).await.unwrap();
    let named = Some("oauth://accounts.google.com/ann@gmail.com");
    assert!(servers.iter().all(|s| s.credential_ref.as_deref() == named));
}

async fn started(h: &Harness) -> SetupId {
    let id = h.setup.start_setup(USER, "Ann").unwrap();
    h.setup.wait_for_lookup(id).await.unwrap();
    id
}

/// Waits for a stage after `WaitingForBrowser` that ends the sign-in.
async fn settled(h: &Harness, id: SetupId) -> SetupStage {
    for _ in 0..300 {
        let last = h.events.last(id);
        if matches!(
            last,
            SetupStage::Verified | SetupStage::Failed { .. } | SetupStage::OAuthFailed { .. }
        ) {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no final stage: {:?}", h.events.stages(id));
}

#[tokio::test]
async fn sign_in_with_google_verifies_and_saves_the_grant() {
    let (h, oauth) = world(Arc::new(Approve)).await;
    let id = started(&h).await;
    assert_eq!(
        h.setup.oauth_provider(id).unwrap(),
        None,
        "the lookup found no OAuth config"
    );
    h.setup.setup_oauth_start(id, Some(config())).await.unwrap();
    assert_eq!(
        h.setup.oauth_provider(id).unwrap(),
        Some(OAuthProvider::Google)
    );
    assert_eq!(settled(&h, id).await, SetupStage::Verified);
    let stages = h.events.stages(id);
    assert!(stages.contains(&SetupStage::WaitingForBrowser {
        provider: OAuthProvider::Google,
        reopen_after_ms: 3000
    }));
    let account = h.setup.finish_setup(id).await.unwrap();
    assert_grant_saved(&h, &oauth, account).await;
}

#[tokio::test]
async fn a_denied_consent_is_an_oauth_failure() {
    let (h, oauth) = world(Arc::new(Approve)).await;
    oauth.set_decision(Decision::Deny);
    let id = started(&h).await;
    h.setup.setup_oauth_start(id, Some(config())).await.unwrap();
    assert_eq!(
        settled(&h, id).await,
        SetupStage::OAuthFailed {
            failure: OAuthFailure::Denied
        }
    );
    assert!(h.setup.finish_setup(id).await.is_err(), "nothing to save");
}

#[tokio::test]
async fn cancel_stops_the_waiting_sign_in_and_a_restart_opens_it_again() {
    let (h, oauth) = world(Arc::new(Ignore)).await;
    let id = started(&h).await;
    h.setup.setup_oauth_start(id, Some(config())).await.unwrap();
    h.setup.setup_oauth_cancel(id).await.unwrap();
    h.setup.setup_oauth_start(id, None).await.unwrap();
    h.setup.setup_oauth_cancel(id).await.unwrap();
    let waits = h
        .events
        .stages(id)
        .into_iter()
        .filter(|s| matches!(s, SetupStage::WaitingForBrowser { .. }));
    assert_eq!(waits.count(), 2);
    assert_eq!(oauth.token_requests(), (0, 0));
}

#[tokio::test]
async fn without_a_client_id_there_is_no_provider_button() {
    let oauth = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let context = OAuthContext::new(ClientIds::default(), HttpClient::new().unwrap());
    let h = harness_with(MapDialer::new(), vec![], Some(context)).await;
    let id = started(&h).await;
    assert!(h.setup.setup_oauth_start(id, Some(config())).await.is_err());
    assert_eq!(h.setup.oauth_provider(id).unwrap(), None);
    drop(oauth);
}
