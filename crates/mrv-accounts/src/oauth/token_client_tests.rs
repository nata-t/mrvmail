use serde_json::json;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

async fn server_answering(status: u16, body: serde_json::Value) -> (MockServer, String) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    let url = format!("{}/token", server.uri());
    (server, url)
}

fn endpoint<'a>(url: &'a str, secret: Option<&'a Secret>) -> TokenEndpoint<'a> {
    TokenEndpoint {
        url,
        client_id: "client-1",
        client_secret: secret,
    }
}

async fn sent_body(server: &MockServer) -> String {
    let requests = server.received_requests().await.unwrap();
    String::from_utf8(requests[0].body.clone()).unwrap()
}

async fn exchange(url: &str, secret: Option<&Secret>) -> Result<TokenResponse, OAuthError> {
    let http = HttpClient::new().unwrap();
    let code = AuthCode(Secret::new("code/1".into()));
    let verifier = PkceVerifier::from_string("verifier-1".into());
    exchange_code(
        &http,
        endpoint(url, secret),
        &code,
        (&verifier, "http://127.0.0.1:5"),
    )
    .await
}

#[tokio::test]
async fn a_code_exchange_sends_the_pkce_form() {
    let (server, url) = server_answering(
        200,
        json!({"access_token": "at", "refresh_token": "rt", "expires_in": 3599, "scope": "s1 s2"}),
    )
    .await;
    let reply = exchange(&url, None).await.unwrap();
    assert_eq!(reply.access_token.expose(), "at");
    assert_eq!(reply.refresh_token.unwrap().expose(), "rt");
    assert_eq!(reply.expires_in, Some(3599));
    assert_eq!(reply.scope.unwrap().to_string(), "s1 s2");
    assert_eq!(
        sent_body(&server).await,
        "client_id=client-1&grant_type=authorization_code&code=code%2F1\
         &redirect_uri=http%3A%2F%2F127.0.0.1%3A5&code_verifier=verifier-1"
    );
}

#[tokio::test]
async fn the_secret_is_sent_only_when_configured() {
    let (server, url) = server_answering(200, json!({"access_token": "at"})).await;
    let secret = Secret::new("shh".into());
    exchange(&url, Some(&secret)).await.unwrap();
    assert!(
        sent_body(&server)
            .await
            .starts_with("client_id=client-1&client_secret=shh&")
    );
}

#[tokio::test]
async fn a_refresh_sends_the_refresh_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_string_contains(
            "grant_type=refresh_token&refresh_token=rt-1",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access_token": "new"})))
        .mount(&server)
        .await;
    let url = format!("{}/token", server.uri());
    let http = HttpClient::new().unwrap();
    let reply = refresh(&http, endpoint(&url, None), &Secret::new("rt-1".into()))
        .await
        .unwrap();
    assert_eq!(reply.access_token.expose(), "new");
    assert!(reply.refresh_token.is_none());
}

#[tokio::test]
async fn no_expires_in_means_no_expiry_and_string_seconds_are_read() {
    let (_server, url) = server_answering(200, json!({"access_token": "at"})).await;
    assert_eq!(exchange(&url, None).await.unwrap().expires_in, None);
    let (_server, url) =
        server_answering(200, json!({"access_token": "at", "expires_in": "60"})).await;
    assert_eq!(exchange(&url, None).await.unwrap().expires_in, Some(60));
}

#[tokio::test]
async fn invalid_grant_is_its_own_error() {
    let (_server, url) = server_answering(400, json!({"error": "invalid_grant"})).await;
    assert!(matches!(
        exchange(&url, None).await,
        Err(OAuthError::InvalidGrant)
    ));
}

#[tokio::test]
async fn other_errors_keep_the_server_text() {
    let (_server, url) = server_answering(
        401,
        json!({"error": "invalid_client", "error_description": "Unauthorized"}),
    )
    .await;
    let error = exchange(&url, None).await.unwrap_err();
    assert!(
        matches!(&error, OAuthError::Server { error, description }
            if error == "invalid_client" && description.as_deref() == Some("Unauthorized")),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_non_json_or_tokenless_answer_is_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>"))
        .mount(&server)
        .await;
    let url = format!("{}/token", server.uri());
    let error = exchange(&url, None).await.unwrap_err();
    assert!(matches!(&error, OAuthError::Server { error, .. } if error == "http_502"));
    let (_server, url) = server_answering(200, json!({"token_type": "Bearer"})).await;
    let error = exchange(&url, None).await.unwrap_err();
    assert!(matches!(&error, OAuthError::Server { error, .. } if error == "no_access_token"));
}

#[tokio::test]
async fn an_unreachable_endpoint_is_an_http_error() {
    let error = exchange("http://127.0.0.1:9/token", None)
        .await
        .unwrap_err();
    assert!(matches!(error, OAuthError::Http(_)), "{error:?}");
}

#[test]
fn tokens_never_print() {
    let reply = TokenResponse {
        access_token: Secret::new("at-secret".into()),
        refresh_token: Some(Secret::new("rt-secret".into())),
        expires_in: None,
        scope: None,
    };
    let text = format!("{reply:?}");
    assert!(!text.contains("at-secret") && !text.contains("rt-secret"));
}

#[test]
fn microsoft_may_leave_out_offline_access() {
    let requested =
        ScopeSet::parse("https://outlook.office.com/IMAP.AccessAsUser.All offline_access");
    let reply = ScopeSet::parse("https://outlook.office.com/IMAP.AccessAsUser.All");
    let granted = granted_scope(
        &requested,
        Some(&reply),
        crate::oauth::MICROSOFT.token_endpoint,
    );
    assert!(granted.covers(&requested));
    let elsewhere = granted_scope(&requested, Some(&reply), "https://example.com/token");
    assert!(!elsewhere.covers(&requested));
}

#[test]
fn no_scope_in_the_reply_means_the_requested_one() {
    let requested = ScopeSet::parse("https://mail.google.com/");
    assert_eq!(
        granted_scope(&requested, None, "https://x/token"),
        requested
    );
}
