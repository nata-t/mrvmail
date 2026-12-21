use std::time::Duration;

use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

fn url(server: &MockServer, path: &str) -> Url {
    Url::parse(&format!("{}{path}", server.uri())).unwrap()
}

fn text(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "text/plain")
}

fn foo_bar() -> BasicAuth {
    BasicAuth {
        username: "foo".into(),
        password: Zeroizing::new("bar".into()),
    }
}

// Ported from test_fetchHTTP.js test_get
#[tokio::test]
async fn test_get() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/testget"))
        .respond_with(text("foo"))
        .expect(1)
        .mount(&server)
        .await;
    let client = HttpClient::new().unwrap();
    let body = client
        .fetch(&url(&server, "/testget"), &FetchOptions::default())
        .await
        .unwrap();
    assert_eq!(body.text, "foo");
    assert_eq!(body.content_type.as_deref(), Some("text/plain"));
}

// Ported from test_fetchHTTP.js test_get_urlArgs
#[tokio::test]
async fn test_get_url_args() {
    let server = MockServer::start().await;
    Mock::given(path("/testget"))
        .and(query_param("foo", "bär"))
        .and(query_param("extra", "lorem ipsum"))
        .respond_with(text("foo"))
        .expect(1)
        .mount(&server)
        .await;
    let options = FetchOptions {
        query: vec![
            ("foo".into(), "bär".into()),
            ("test".into(), "1".into()),
            ("extra".into(), "lorem ipsum".into()),
        ],
        ..FetchOptions::default()
    };
    let body = HttpClient::new()
        .unwrap()
        .fetch(&url(&server, "/testget"), &options)
        .await
        .unwrap();
    assert_eq!(
        body.url.query(),
        Some("foo=b%C3%A4r&test=1&extra=lorem+ipsum")
    );
}

// Ported from test_fetchHTTP.js test_get_headers
#[tokio::test]
async fn test_get_headers() {
    let server = MockServer::start().await;
    Mock::given(path("/testget"))
        .and(header("Foo", "Bar"))
        .respond_with(text("baz"))
        .expect(1)
        .mount(&server)
        .await;
    let options = FetchOptions {
        headers: vec![("Foo".into(), "Bar".into())],
        ..FetchOptions::default()
    };
    let client = HttpClient::new().unwrap();
    let body = client
        .fetch(&url(&server, "/testget"), &options)
        .await
        .unwrap();
    assert_eq!(body.text, "baz");
}

// Ported from test_fetchHTTP.js test_get_authenticated
#[tokio::test]
async fn test_get_authenticated() {
    let server = MockServer::start().await;
    Mock::given(path("/authenticated"))
        .and(header("Authorization", "Basic Zm9vOmJhcg=="))
        .respond_with(text("Success"))
        .expect(1)
        .mount(&server)
        .await;
    let options = FetchOptions {
        basic_auth: Some(foo_bar()),
        ..FetchOptions::default()
    };
    let client = HttpClient::new().unwrap();
    let body = client
        .fetch(&url(&server, "/authenticated"), &options)
        .await
        .unwrap();
    assert_eq!(body.text, "Success");
}

#[tokio::test]
async fn an_empty_password_sends_no_credentials() {
    let server = MockServer::start().await;
    Mock::given(path("/open"))
        .respond_with(text("ok"))
        .mount(&server)
        .await;
    let options = FetchOptions {
        basic_auth: Some(BasicAuth {
            password: Zeroizing::new(String::new()),
            ..foo_bar()
        }),
        ..FetchOptions::default()
    };
    let client = HttpClient::new().unwrap();
    client
        .fetch(&url(&server, "/open"), &options)
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert!(!requests[0].headers.contains_key("authorization"));
}

// Ported from test_fetchHTTP.js test_get_serverError
#[tokio::test]
async fn test_get_server_error() {
    let server = MockServer::start().await;
    Mock::given(path("/server-error"))
        .respond_with(ResponseTemplate::new(501).set_body_string("Oops"))
        .mount(&server)
        .await;
    let target = url(&server, "/server-error");
    let error = HttpClient::new()
        .unwrap()
        .fetch(&target, &FetchOptions::default())
        .await
        .unwrap_err();
    assert!(
        matches!(&error, HttpError::Status { status: 501, url } if *url == target),
        "{error:?}"
    );
}

// Ported from test_fetchHTTP.js test_get_timeout
#[tokio::test]
async fn test_get_timeout() {
    let server = MockServer::start().await;
    Mock::given(path("/aborted"))
        .respond_with(text("late").set_delay(Duration::from_secs(6)))
        .mount(&server)
        .await;
    let options = FetchOptions {
        timeout: Duration::from_millis(100),
        ..FetchOptions::default()
    };
    let error = HttpClient::new()
        .unwrap()
        .fetch(&url(&server, "/aborted"), &options)
        .await
        .unwrap_err();
    assert!(matches!(error, HttpError::Timeout { .. }), "{error:?}");
}

#[test]
fn the_password_is_never_printed() {
    assert_eq!(format!("{:?}", foo_bar()), "BasicAuth(foo, ***)");
}
