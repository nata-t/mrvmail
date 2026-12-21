use wiremock::matchers::{header, path};
use wiremock::{Mock, ResponseTemplate};
use zeroize::Zeroizing;

use super::*;
use crate::BasicAuth;
use crate::testing::MockSite;

const FOO_BAR: &str = "Basic Zm9vOmJhcg==";

fn u(text: &str) -> Url {
    Url::parse(text).unwrap()
}

fn with_foo_bar() -> FetchOptions {
    FetchOptions {
        basic_auth: Some(BasicAuth {
            username: "foo".into(),
            password: Zeroizing::new("bar".into()),
        }),
        ..FetchOptions::default()
    }
}

fn redirect_to(target: &str) -> ResponseTemplate {
    ResponseTemplate::new(302).insert_header("Location", target)
}

async fn site() -> MockSite {
    MockSite::start(&["test.test", "alt.test.test", "dav.test"])
        .await
        .unwrap()
}

/// `setUpAuthRedirect`: `/redirect-auth` redirects to `target`, and
/// `/target` answers only requests that carry the credentials.
async fn set_up_auth_redirect(site: &MockSite, target: &str) {
    Mock::given(path("/redirect-auth"))
        .respond_with(redirect_to(target))
        .mount(site.server())
        .await;
    Mock::given(path("/target"))
        .and(header("Authorization", FOO_BAR))
        .respond_with(ResponseTemplate::new(200).set_body_raw("Success", "text/plain"))
        .with_priority(1)
        .mount(site.server())
        .await;
    Mock::given(path("/target"))
        .respond_with(ResponseTemplate::new(401))
        .with_priority(2)
        .mount(site.server())
        .await;
}

/// The `Authorization` header of each request `/target` received.
async fn target_auth_headers(site: &MockSite) -> Vec<Option<String>> {
    let requests = site.server().received_requests().await.unwrap();
    requests
        .iter()
        .filter(|request| request.url.path() == "/target")
        .map(|request| {
            let auth = request.headers.get("authorization");
            auth.map(|value| value.to_str().unwrap().to_owned())
        })
        .collect()
}

// Ported from test_fetchHTTP.js test_get_redirect
#[tokio::test]
async fn test_get_redirect() {
    let site = site().await;
    Mock::given(path("/redirect"))
        .and(header("Authorization", FOO_BAR))
        .respond_with(ResponseTemplate::new(301).insert_header("Location", "http://example.com/"))
        .expect(1)
        .mount(site.server())
        .await;
    // example.com goes to a closed local port, never to the internet.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_addr = closed.local_addr().unwrap();
    drop(closed);
    let client = site
        .client_builder()
        .unwrap()
        .resolve("example.com", closed_addr)
        .build()
        .unwrap();
    let error = client
        .fetch(&u("http://test.test/redirect"), &with_foo_bar())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, HttpError::Network { url, .. } if url.as_str() == "http://example.com/"),
        "{error:?}"
    );
}

// Ported from test_fetchHTTP.js test_get_redirect_sameSite
#[tokio::test]
async fn test_get_redirect_same_site() {
    let site = site().await;
    set_up_auth_redirect(&site, "https://alt.test.test/target").await;
    let client = site.client().unwrap();
    let body = client
        .fetch(&u("https://test.test/redirect-auth"), &with_foo_bar())
        .await
        .unwrap();
    assert_eq!(body.text, "Success");
    assert_eq!(body.url.as_str(), "https://alt.test.test/target");
    assert_eq!(
        target_auth_headers(&site).await,
        [None, Some(FOO_BAR.to_owned())]
    );
}

// Ported from test_fetchHTTP.js test_get_redirect_crossSite
#[tokio::test]
async fn test_get_redirect_cross_site() {
    let site = site().await;
    set_up_auth_redirect(&site, "https://dav.test/target").await;
    let client = site.client().unwrap();
    let error = client
        .fetch(&u("https://test.test/redirect-auth"), &with_foo_bar())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, HttpError::RedirectNeedsConsent { url } if url.as_str() == "https://dav.test/target"),
        "{error:?}"
    );
    assert_eq!(target_auth_headers(&site).await, [None]);
}

// Ported from test_fetchHTTP.js test_get_redirect_downgrade
#[tokio::test]
async fn test_get_redirect_downgrade() {
    let site = site().await;
    set_up_auth_redirect(&site, "http://test.test/target").await;
    let client = site.client().unwrap();
    let error = client
        .fetch(&u("https://test.test/redirect-auth"), &with_foo_bar())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, HttpError::Status { status: 401, url } if url.as_str() == "http://test.test/target"),
        "{error:?}"
    );
    let headers = target_auth_headers(&site).await;
    assert!(headers.iter().all(Option::is_none), "{headers:?}");
}

// Ported from test_fetchHTTP.js test_get_redirect_downgradeUnauthenticated
#[tokio::test]
async fn test_get_redirect_downgrade_unauthenticated() {
    let site = site().await;
    Mock::given(path("/redirect-auth"))
        .respond_with(redirect_to("http://test.test/open"))
        .mount(site.server())
        .await;
    Mock::given(path("/open"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("Forged", "text/plain"))
        .mount(site.server())
        .await;
    let client = site.client().unwrap();
    let error = client
        .fetch(&u("https://test.test/redirect-auth"), &with_foo_bar())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, HttpError::Downgraded { url } if url.as_str() == "http://test.test/open"),
        "{error:?}"
    );
}

#[tokio::test]
async fn an_unauthenticated_redirect_is_followed() {
    let site = site().await;
    set_up_auth_redirect(&site, "https://dav.test/open").await;
    Mock::given(path("/open"))
        .respond_with(ResponseTemplate::new(200).set_body_string("public"))
        .mount(site.server())
        .await;
    let client = site.client().unwrap();
    let body = client
        .fetch(
            &u("https://test.test/redirect-auth"),
            &FetchOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(body.text, "public");
}

#[tokio::test]
async fn a_redirect_loop_stops_after_five() {
    let site = site().await;
    Mock::given(path("/loop"))
        .respond_with(redirect_to("/loop"))
        .mount(site.server())
        .await;
    let client = site.client().unwrap();
    let error = client
        .fetch(&u("https://test.test/loop"), &FetchOptions::default())
        .await
        .unwrap_err();
    assert!(
        matches!(error, HttpError::TooManyRedirects { .. }),
        "{error:?}"
    );
    let requests = site.server().received_requests().await.unwrap();
    assert_eq!(requests.len(), MAX_REDIRECTS + 1);
}

#[test]
fn credentials_go_only_to_https_on_the_same_site() {
    let from = u("https://test.test/a");
    assert!(can_forward_credentials(
        &from,
        &u("https://alt.test.test/b")
    ));
    assert!(!can_forward_credentials(&from, &u("http://test.test/b")));
    assert!(!can_forward_credentials(&from, &u("https://dav.test/b")));
    let bbc = u("https://www.bbc.co.uk/");
    assert!(can_forward_credentials(&bbc, &u("https://mail.bbc.co.uk/")));
    assert!(!can_forward_credentials(&bbc, &u("https://other.co.uk/")));
}
