//! XOAUTH2 and OAUTHBEARER on both fake mail servers, over real connections.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::OAuthLogins;
use crate::fake_imap::FakeImap;
use crate::fake_imap::extensions::OAuth2;
use crate::fake_oauth::TokenRegistry;
use crate::fake_server::test_client::TestClient;
use crate::fake_smtp::FakeSmtp;

const SCOPE: &str = "test_mail";

fn logins() -> OAuthLogins {
    let registry = TokenRegistry::default();
    registry.grant("good-token", SCOPE);
    registry.grant("other-scope", "test_calendar");
    OAuthLogins {
        registry,
        scope: SCOPE.into(),
    }
}

fn mechanisms() -> Vec<String> {
    vec!["OAUTHBEARER".into(), "XOAUTH2".into()]
}

fn xoauth2(token: &str) -> String {
    STANDARD.encode(format!("user=user\x01auth=Bearer {token}\x01\x01"))
}

fn bearer(token: &str) -> String {
    STANDARD.encode(format!(
        "n,a=user,\x01host=localhost\x01port=1\x01auth=Bearer {token}\x01\x01"
    ))
}

fn error_status(challenge: &str) -> String {
    let json = STANDARD.decode(challenge.trim()).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
    value["status"].as_str().unwrap().to_owned()
}

async fn imap() -> (crate::FakeServer, TestClient) {
    let options = FakeImap {
        mechanisms: mechanisms(),
        ..FakeImap::default()
    }
    .extension(OAuth2::new(logins()));
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    (server, client)
}

async fn smtp() -> (crate::FakeServer, TestClient) {
    let options = FakeSmtp {
        mechanisms: mechanisms(),
        oauth: Some(logins()),
        ..FakeSmtp::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    client.ask("EHLO me", "250 ").await;
    (server, client)
}

#[tokio::test]
async fn imap_oauth2_advertises_both_mechanisms_and_sasl_ir() {
    let (_server, mut client) = imap().await;
    let capa = client.ask("1 CAPABILITY", "1 ").await;
    assert!(capa[0].contains("SASL-IR"), "{capa:?}");
    assert!(
        capa[0].contains("AUTH=OAUTHBEARER AUTH=XOAUTH2"),
        "{capa:?}"
    );
}

#[tokio::test]
async fn imap_oauth2_accepts_a_valid_token_inline_or_after_a_continuation() {
    let (_server, mut client) = imap().await;
    let reply = client
        .ask(
            &format!("1 AUTHENTICATE XOAUTH2 {}", xoauth2("good-token")),
            "1 ",
        )
        .await;
    assert!(reply[0].starts_with("1 OK"), "{reply:?}");
    let (_server, mut client) = imap().await;
    client.send("2 AUTHENTICATE OAUTHBEARER").await;
    assert_eq!(client.line().await, "+");
    let reply = client.ask(&bearer("good-token"), "2 ").await;
    assert!(reply[0].starts_with("2 OK"), "{reply:?}");
}

#[tokio::test]
async fn imap_oauth2_sends_an_error_challenge_then_no() {
    let (_server, mut client) = imap().await;
    client
        .send(&format!(
            "1 AUTHENTICATE OAUTHBEARER {}",
            bearer("other-scope")
        ))
        .await;
    let challenge = client.line().await;
    let challenge = challenge.strip_prefix("+ ").unwrap();
    assert_eq!(error_status(challenge), "invalid_token");
    let reply = client.ask("AQ==", "1 ").await;
    assert!(
        reply[0].starts_with("1 NO [AUTHENTICATIONFAILED]"),
        "{reply:?}"
    );
}

#[tokio::test]
async fn smtp_oauth2_accepts_a_valid_token() {
    let (_server, mut client) = smtp().await;
    let reply = client
        .ask(&format!("AUTH XOAUTH2 {}", xoauth2("good-token")), "235")
        .await;
    assert_eq!(reply.last().unwrap(), "235 2.7.0 Hello friend!");
}

// Ported from Smtpd.sys.mjs SMTP_OAUTH2_handler: a 334 error challenge, an
// empty answer, then 535.
#[tokio::test]
async fn smtp_oauth2_sends_a_334_error_challenge_then_535() {
    let (_server, mut client) = smtp().await;
    client
        .send(&format!("AUTH XOAUTH2 {}", xoauth2("revoked")))
        .await;
    let challenge = client.line().await;
    assert_eq!(error_status(challenge.strip_prefix("334 ").unwrap()), "401");
    let reply = client.ask("", "535").await;
    assert!(reply.last().unwrap().starts_with("535 "));
}

#[tokio::test]
async fn smtp_oauth2_refuses_an_auth_line_over_512_bytes() {
    let (_server, mut client) = smtp().await;
    let long = xoauth2(&"t".repeat(600));
    let reply = client.ask(&format!("AUTH XOAUTH2 {long}"), "500").await;
    assert_eq!(reply.last().unwrap(), "500 5.5.2 Line too long");
}

#[tokio::test]
async fn oauth2_mechanisms_are_refused_without_oauth_logins() {
    let options = FakeImap {
        mechanisms: mechanisms(),
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    let reply = client
        .ask(
            &format!("1 AUTHENTICATE XOAUTH2 {}", xoauth2("good-token")),
            "1 ",
        )
        .await;
    assert!(reply[0].starts_with("1 NO"), "{reply:?}");
}
