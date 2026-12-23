//! The whole browser sign-in against `mrv_testkit::fake_oauth`. Ports
//! `testExternalRequestRedirectURI`, `testCooldown` and
//! `testExternalRequestRejectsMismatchedState` from `test_oAuth2Module.js`.
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_accounts::{
    BrowserOpener, ClientCredentials, Endpoints, FlowRequest, OAuthError, OAuthFlow, RedirectHost,
    ScopeSet,
};
use mrv_net::{HttpClient, Url};
use mrv_testkit::fake_oauth::{Decision, FakeOAuth, FakeOAuthOptions};
use mrv_types::CancelToken;

const ISSUER: &str = "https://issuer.test";

/// What the "user" does in the browser.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    /// Approves; the browser follows the redirect to the app.
    Follow,
    /// The redirect reaches the app with someone else's `state`.
    SwapState,
    /// Never comes back.
    Ignore,
}

/// A browser that opens URLs with an HTTP client.
#[derive(Clone)]
struct TestBrowser {
    act: Act,
    opened: Arc<Mutex<Vec<Url>>>,
}

impl TestBrowser {
    fn new(act: Act) -> Self {
        Self {
            act,
            opened: Arc::default(),
        }
    }

    fn last_opened(&self) -> Url {
        self.opened.lock().unwrap().last().unwrap().clone()
    }
}

impl BrowserOpener for TestBrowser {
    fn open(&self, url: &Url) -> Result<(), String> {
        self.opened.lock().unwrap().push(url.clone());
        let (act, url) = (self.act, url.clone());
        tokio::spawn(async move {
            let client = reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap();
            let reply = client.get(url).send().await.unwrap();
            let Some(location) = reply.headers().get("location") else {
                return;
            };
            let mut back = Url::parse(location.to_str().unwrap()).unwrap();
            if act == Act::SwapState {
                let pairs: Vec<(String, String)> = back.query_pairs().into_owned().collect();
                let mut query = back.query_pairs_mut();
                query.clear();
                for (key, value) in pairs {
                    let value = if key == "state" {
                        "mismatched-state".to_owned()
                    } else {
                        value
                    };
                    query.append_pair(&key, &value);
                }
            }
            if act != Act::Ignore {
                let _ = client.get(back).send().await;
            }
        });
        Ok(())
    }
}

struct BrokenBrowser;

impl BrowserOpener for BrokenBrowser {
    fn open(&self, _url: &Url) -> Result<(), String> {
        Err("no browser".into())
    }
}

async fn fake() -> FakeOAuth {
    let options = FakeOAuthOptions {
        issuer: Some(ISSUER.into()),
        ..FakeOAuthOptions::default()
    };
    FakeOAuth::start(options).await.unwrap()
}

fn request(server: &FakeOAuth, redirect_host: RedirectHost) -> FlowRequest {
    FlowRequest {
        endpoints: Endpoints {
            id: "issuer.test".into(),
            auth_endpoint: server.auth_endpoint(),
            token_endpoint: server.token_endpoint(),
            issuer_identifier: Some(ISSUER.into()),
            redirect_host,
        },
        client: ClientCredentials {
            client_id: "test_client_id".into(),
            client_secret: None,
        },
        scope: ScopeSet::parse("test_mail"),
        login_hint: Some("romeo@foo.invalid".into()),
    }
}

fn flow(cooldown: Duration) -> OAuthFlow {
    OAuthFlow::with_cooldown(HttpClient::new().unwrap(), cooldown)
}

fn param(url: &Url, name: &str) -> Option<String> {
    url.query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

#[tokio::test]
async fn a_sign_in_returns_tokens_the_fake_mail_servers_accept() {
    let server = fake().await;
    let browser = TestBrowser::new(Act::Follow);
    let flow = flow(Duration::ZERO);
    let tokens = flow
        .run(
            &request(&server, RedirectHost::Loopback127),
            &browser,
            &CancelToken::new(),
        )
        .await
        .unwrap();
    assert!(
        server
            .registry()
            .validate_token(tokens.access_token.expose(), "test_mail")
    );
    assert!(tokens.refresh_token.is_some());
    assert_eq!(tokens.expires_in, Some(3600));
    assert_eq!(tokens.scope.to_string(), "test_mail");
    let opened = browser.last_opened();
    assert_eq!(
        param(&opened, "login_hint").as_deref(),
        Some("romeo@foo.invalid")
    );
    assert_eq!(param(&opened, "scope").as_deref(), Some("test_mail"));
    assert_eq!(param(&opened, "state").unwrap().len(), 43);
    assert_eq!(server.token_requests(), (1, 0));
}

// Ported from testExternalRequestRedirectURI: the redirect URI keeps the
// registered host and gains the listener's port.
#[tokio::test]
async fn the_redirect_uri_keeps_the_registered_host() {
    let server = fake().await;
    for (host, name) in [
        (RedirectHost::Loopback127, "127.0.0.1"),
        (RedirectHost::Localhost, "localhost"),
    ] {
        let browser = TestBrowser::new(Act::Follow);
        flow(Duration::ZERO)
            .run(&request(&server, host), &browser, &CancelToken::new())
            .await
            .unwrap();
        let redirect = Url::parse(&param(&browser.last_opened(), "redirect_uri").unwrap()).unwrap();
        assert_eq!(redirect.host_str(), Some(name));
        assert!(redirect.port().is_some());
        assert_eq!(
            redirect.as_str().trim_end_matches('/'),
            format!("http://{name}:{}", redirect.port().unwrap())
        );
    }
}

// Ported from testExternalRequestRejectsMismatchedState.
#[tokio::test]
async fn a_mismatched_state_fails_without_a_token_request() {
    let server = fake().await;
    let result = flow(Duration::ZERO)
        .run(
            &request(&server, RedirectHost::Loopback127),
            &TestBrowser::new(Act::SwapState),
            &CancelToken::new(),
        )
        .await;
    assert!(
        matches!(result, Err(OAuthError::StateMismatch)),
        "{result:?}"
    );
    assert_eq!(server.token_requests(), (0, 0));
}

#[tokio::test]
async fn a_denied_consent_is_denied() {
    let server = fake().await;
    server.set_decision(Decision::Deny);
    let result = flow(Duration::ZERO)
        .run(
            &request(&server, RedirectHost::Loopback127),
            &TestBrowser::new(Act::Follow),
            &CancelToken::new(),
        )
        .await;
    assert!(matches!(result, Err(OAuthError::Denied)), "{result:?}");
}

// Ported from testCooldown, with a short cooldown instead of 3 s.
#[tokio::test]
async fn a_second_launch_waits_for_the_cooldown() {
    let server = fake().await;
    let flow = flow(Duration::from_millis(300));
    let request = request(&server, RedirectHost::Loopback127);
    let browser = TestBrowser::new(Act::Follow);
    flow.run(&request, &browser, &CancelToken::new())
        .await
        .unwrap();
    let second = flow.run(&request, &browser, &CancelToken::new()).await;
    assert!(
        matches!(second, Err(OAuthError::CoolingDown { .. })),
        "{second:?}"
    );
    tokio::time::sleep(Duration::from_millis(350)).await;
    flow.run(&request, &browser, &CancelToken::new())
        .await
        .unwrap();
    assert_eq!(server.authorize_requests(), 2);
}

#[tokio::test]
async fn one_sign_in_per_issuer_until_it_is_cancelled() {
    let server = fake().await;
    let flow = flow(Duration::ZERO);
    let request = request(&server, RedirectHost::Loopback127);
    let cancel = CancelToken::new();
    let waiting = {
        let (flow, request, cancel) = (flow.clone(), request.clone(), cancel.clone());
        tokio::spawn(async move {
            flow.run(&request, &TestBrowser::new(Act::Ignore), &cancel)
                .await
        })
    };
    tokio::time::sleep(Duration::from_millis(100)).await;
    let second = flow
        .run(
            &request,
            &TestBrowser::new(Act::Follow),
            &CancelToken::new(),
        )
        .await;
    assert!(
        matches!(second, Err(OAuthError::AlreadyRunning)),
        "{second:?}"
    );
    cancel.cancel();
    assert!(matches!(waiting.await.unwrap(), Err(OAuthError::Cancelled)));
    flow.run(
        &request,
        &TestBrowser::new(Act::Follow),
        &CancelToken::new(),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_browser_that_does_not_start_releases_the_issuer() {
    let server = fake().await;
    let flow = flow(Duration::from_secs(60));
    let request = request(&server, RedirectHost::Loopback127);
    let result = flow
        .run(&request, &BrokenBrowser, &CancelToken::new())
        .await;
    assert!(matches!(result, Err(OAuthError::Browser(_))), "{result:?}");
    // No launch, so no cooldown either.
    flow.run(
        &request,
        &TestBrowser::new(Act::Follow),
        &CancelToken::new(),
    )
    .await
    .unwrap();
}
