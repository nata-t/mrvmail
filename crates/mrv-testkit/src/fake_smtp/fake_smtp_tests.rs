use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::*;
use crate::fake_server::TlsMode;
use crate::fake_server::test_client::TestClient;
use crate::sasl_decode::cram_md5_digest;

fn b64(text: &str) -> String {
    STANDARD.encode(text)
}

async fn greeted(client: &mut TestClient) {
    assert_eq!(client.line().await, "220 fakeserver ESMTP ready");
}

const EHLO_REPLY: [&str; 5] = [
    "250-fakeserver greets you",
    "250-8BITMIME",
    "250-SIZE",
    "250-AUTH CRAM-MD5 PLAIN LOGIN",
    "250 HELP",
];

// Ported from test_guessConfig.js testSocketUtilSMTP: the probe's exchange.
#[tokio::test]
async fn plain_server_answers_ehlo_and_quit() {
    let server = FakeSmtp::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    assert_eq!(client.ask("EHLO [127.0.0.1]", "250 ").await, EHLO_REPLY);
    assert_eq!(client.ask("QUIT", "221").await, ["221 done"]);
    assert_eq!(server.commands(), ["EHLO", "QUIT"]);
}

// Ported from test_guessConfig.js testSocketUtilSMTPSecure.
#[tokio::test]
async fn implicit_tls_server_speaks_smtp_over_tls() {
    let server = FakeSmtp::with_tls(TlsMode::Implicit).start().await.unwrap();
    let mut client = TestClient::tls(&server).await;
    greeted(&mut client).await;
    assert_eq!(client.ask("EHLO [127.0.0.1]", "250 ").await, EHLO_REPLY);
}

// Ported from test_guessConfig.js testSocketUtilSMTPStartTLS, plus the upgrade.
#[tokio::test]
async fn starttls_is_offered_until_tls_is_on() {
    let server = FakeSmtp::with_tls(TlsMode::StartTls).start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let ehlo = client.ask("EHLO [127.0.0.1]", "250 ").await;
    assert!(ehlo.contains(&"250-STARTTLS".to_owned()));
    assert_eq!(
        client.ask("STARTTLS", "220").await,
        ["220 Ready to start TLS"]
    );
    let mut client = client.upgrade(&server).await;
    assert_eq!(client.ask("EHLO [127.0.0.1]", "250 ").await, EHLO_REPLY);
    let again = client.ask("STARTTLS", "454").await;
    assert_eq!(again, ["454 4.7.0 TLS not available"]);
}

#[tokio::test]
async fn auth_plain_with_an_initial_response() {
    let server = FakeSmtp::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let wrong = client
        .ask(&format!("AUTH PLAIN {}", b64("\0user\0nope")), "5")
        .await;
    assert_eq!(wrong, ["535 5.7.8 Wrong username or password, crook!"]);
    let right = client
        .ask(&format!("AUTH PLAIN {}", b64("\0user\0password")), "2")
        .await;
    assert_eq!(right, ["235 2.7.0 Hello friend!"]);
    let again = client.ask("AUTH PLAIN", "5").await;
    assert!(again[0].starts_with("503"));
}

#[tokio::test]
async fn auth_login_and_cram_md5_take_challenges() {
    let server = FakeSmtp::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    assert_eq!(
        client.ask("AUTH LOGIN", "334").await,
        [format!("334 {}", b64("Username:"))]
    );
    client.ask(&b64("user"), "334").await;
    let failed = client.ask(&b64("wrong"), "5").await;
    assert!(failed[0].starts_with("535"));
    let challenge = client.ask("AUTH CRAM-MD5", "334").await;
    let challenge = challenge[0].trim_start_matches("334 ");
    let digest = cram_md5_digest(challenge, "password").unwrap();
    let done = client.ask(&b64(&format!("user {digest}")), "2").await;
    assert_eq!(done, ["235 2.7.0 Hello friend!"]);
}

#[tokio::test]
async fn configured_credentials_and_mechanisms_are_used() {
    let options = FakeSmtp {
        accepted: crate::Credentials {
            username: "alice@mrv.test".into(),
            password: "pässword".into(),
        },
        mechanisms: vec!["PLAIN".into()],
        ..FakeSmtp::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let ehlo = client.ask("EHLO x", "250 ").await;
    assert!(ehlo.contains(&"250-AUTH PLAIN".to_owned()));
    let refused = client.ask("AUTH LOGIN", "5").await;
    assert!(refused[0].starts_with("504"));
    let creds = b64("\0alice@mrv.test\0pässword");
    let done = client.ask(&format!("AUTH PLAIN {creds}"), "2").await;
    assert_eq!(done, ["235 2.7.0 Hello friend!"]);
}
