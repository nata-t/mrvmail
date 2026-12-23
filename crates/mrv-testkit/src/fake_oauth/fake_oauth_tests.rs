use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use url::Url;
use url::form_urlencoded::Serializer;

use super::*;

const REDIRECT: &str = "http://127.0.0.1:5000";
const VERIFIER: &str = "verifier-0123456789-0123456789-0123456789-0123";

/// Sends one raw request and returns the whole answer.
async fn send(url: &str, method: &str, body: &str) -> String {
    let url = Url::parse(url).unwrap();
    let mut stream = TcpStream::connect((url.host_str().unwrap(), url.port().unwrap()))
        .await
        .unwrap();
    let target = &url[url::Position::BeforePath..];
    let request = format!(
        "{method} {target} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).await.unwrap();
    reply
}

fn form(pairs: &[(&str, &str)]) -> String {
    Serializer::new(String::new()).extend_pairs(pairs).finish()
}

/// Opens `/authorize` and returns the redirect's query pairs.
async fn authorize(server: &FakeOAuth) -> Vec<(String, String)> {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER.as_bytes()));
    let query = form(&[
        ("response_type", "code"),
        ("client_id", "test_client_id"),
        ("scope", "mail"),
        ("state", "st"),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge),
        ("redirect_uri", REDIRECT),
    ]);
    let reply = send(&format!("{}?{query}", server.auth_endpoint()), "GET", "").await;
    assert!(reply.starts_with("HTTP/1.1 302"), "{reply}");
    let location = reply
        .lines()
        .find_map(|line| line.strip_prefix("Location: "))
        .unwrap();
    let location = Url::parse(location).unwrap();
    assert!(location.as_str().starts_with(&format!("{REDIRECT}/?")));
    location.query_pairs().into_owned().collect()
}

fn param<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// POSTs to `/token` and returns the status line and the JSON.
async fn token(server: &FakeOAuth, pairs: &[(&str, &str)]) -> (String, Value) {
    let reply = send(&server.token_endpoint(), "POST", &form(pairs)).await;
    let (head, body) = reply.split_once("\r\n\r\n").unwrap();
    (
        head.lines().next().unwrap().to_owned(),
        serde_json::from_str(body).unwrap(),
    )
}

async fn trade(server: &FakeOAuth, code: &str, verifier: &str) -> (String, Value) {
    let grant = [
        ("client_id", "test_client_id"),
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", REDIRECT),
        ("code_verifier", verifier),
    ];
    token(server, &grant).await
}

async fn refresh(server: &FakeOAuth, refresh_token: &str) -> (String, Value) {
    let grant = [
        ("client_id", "test_client_id"),
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
    ];
    token(server, &grant).await
}

async fn signed_in(server: &FakeOAuth) -> Value {
    let pairs = authorize(server).await;
    trade(server, param(&pairs, "code").unwrap(), VERIFIER)
        .await
        .1
}

fn text<'a>(json: &'a Value, name: &str) -> &'a str {
    json[name].as_str().unwrap()
}

#[tokio::test]
async fn authorize_redirects_with_a_code_the_state_and_the_issuer() {
    let options = FakeOAuthOptions {
        issuer: Some("https://issuer.test".into()),
        ..FakeOAuthOptions::default()
    };
    let server = FakeOAuth::start(options).await.unwrap();
    let pairs = authorize(&server).await;
    assert!(param(&pairs, "code").is_some());
    assert_eq!(param(&pairs, "state"), Some("st"));
    assert_eq!(param(&pairs, "iss"), Some("https://issuer.test"));
    assert_eq!(server.authorize_requests(), 1);
}

#[tokio::test]
async fn a_denied_consent_redirects_with_access_denied() {
    let server = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    server.set_decision(Decision::Deny);
    let pairs = authorize(&server).await;
    assert_eq!(param(&pairs, "error"), Some("access_denied"));
    assert!(param(&pairs, "code").is_none());
}

#[tokio::test]
async fn a_code_with_the_right_verifier_gives_tokens_once() {
    let server = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let pairs = authorize(&server).await;
    let code = param(&pairs, "code").unwrap();
    let (status, json) = trade(&server, code, VERIFIER).await;
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert_eq!(json["expires_in"], 3600);
    assert_eq!(text(&json, "scope"), "mail");
    assert!(
        server
            .registry()
            .validate_token(text(&json, "access_token"), "mail")
    );
    let (status, json) = trade(&server, code, VERIFIER).await;
    assert_eq!(status, "HTTP/1.1 400 Bad Request");
    assert_eq!(json["error"], "invalid_grant");
}

#[tokio::test]
async fn a_wrong_verifier_is_refused() {
    let server = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let pairs = authorize(&server).await;
    let (_, json) = trade(&server, param(&pairs, "code").unwrap(), "other-verifier").await;
    assert_eq!(json["error"], "invalid_grant");
}

#[tokio::test]
async fn the_client_secret_must_match() {
    let options = FakeOAuthOptions {
        client_secret: Some("shh".into()),
        ..FakeOAuthOptions::default()
    };
    let server = FakeOAuth::start(options).await.unwrap();
    let pairs = authorize(&server).await;
    let (status, json) = trade(&server, param(&pairs, "code").unwrap(), VERIFIER).await;
    assert_eq!(status, "HTTP/1.1 401 Unauthorized");
    assert_eq!(json["error"], "invalid_client");
}

#[tokio::test]
async fn refreshing_gives_new_access_tokens_and_rotation_replaces_the_refresh_token() {
    let options = FakeOAuthOptions {
        rotate_tokens: true,
        expires_in: None,
        ..FakeOAuthOptions::default()
    };
    let server = FakeOAuth::start(options).await.unwrap();
    let first = signed_in(&server).await;
    assert!(first.get("expires_in").is_none());
    let old = text(&first, "refresh_token");
    let (_, second) = refresh(&server, old).await;
    assert_ne!(text(&second, "access_token"), text(&first, "access_token"));
    let new = text(&second, "refresh_token");
    assert_ne!(new, old);
    assert_eq!(server.valid_refresh_tokens(), [new.to_owned()]);
    assert_eq!(refresh(&server, old).await.1["error"], "invalid_grant");
    assert_eq!(server.token_requests(), (1, 2));
}

#[tokio::test]
async fn revoked_grants_and_tokens_stop_working() {
    let server = FakeOAuth::start(FakeOAuthOptions::default()).await.unwrap();
    let json = signed_in(&server).await;
    let access = text(&json, "access_token");
    server.registry().revoke_token(access);
    assert!(!server.registry().validate_token(access, "mail"));
    server.revoke_grants();
    let (_, json) = refresh(&server, text(&json, "refresh_token")).await;
    assert_eq!(json["error"], "invalid_grant");
}
