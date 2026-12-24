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
    assert_eq!(client.line().await, "* OK IMAP4rev1 Fakeserver started up");
}

// Ported from test_guessConfig.js testSocketUtilIMAP: the probe's exchange.
#[tokio::test]
async fn plain_server_answers_capability_and_logout() {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    assert_eq!(
        client.ask("1 CAPABILITY", "1 ").await,
        [
            "* CAPABILITY IMAP4rev1 CLIENTID AUTH=CRAM-MD5 AUTH=PLAIN AUTH=LOGIN",
            "1 OK CAPABILITY completed",
        ]
    );
    assert_eq!(
        client.ask("2 LOGOUT", "2 ").await,
        ["* BYE IMAP4rev1 Logging out", "2 OK LOGOUT completed"]
    );
    assert_eq!(server.commands(), ["CAPABILITY", "LOGOUT"]);
}

// Ported from test_guessConfig.js testSocketUtilIMAPSecure.
#[tokio::test]
async fn implicit_tls_server_speaks_imap_over_tls() {
    let server = FakeImap::with_tls(TlsMode::Implicit).start().await.unwrap();
    let mut client = TestClient::tls(&server).await;
    greeted(&mut client).await;
    let reply = client.ask("1 CAPABILITY", "1 ").await;
    assert!(!reply[0].contains("STARTTLS"));
}

// Ported from test_guessConfig.js testSocketUtilIMAPStartTLS, plus the upgrade.
#[tokio::test]
async fn starttls_is_offered_until_tls_is_on() {
    let server = FakeImap::with_tls(TlsMode::StartTls).start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let reply = client.ask("1 CAPABILITY", "1 ").await;
    assert!(reply[0].contains("CLIENTID STARTTLS AUTH=CRAM-MD5"));
    assert_eq!(
        client.ask("2 STARTTLS", "2 ").await,
        ["2 OK Begin TLS negotiation now"]
    );
    let mut client = client.upgrade(&server).await;
    let reply = client.ask("3 CAPABILITY", "3 ").await;
    assert!(!reply[0].contains("STARTTLS"));
    assert_eq!(
        client.ask("4 STARTTLS", "4 ").await,
        ["4 BAD STARTTLS not supported"]
    );
}

#[tokio::test]
async fn login_accepts_only_the_configured_user() {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let wrong = client.ask("1 LOGIN user wrong", "1 ").await;
    assert!(wrong[0].starts_with("1 NO"));
    assert_eq!(
        client.ask(r#"2 LOGIN "user" "password""#, "2 ").await,
        ["2 OK authenticated"]
    );
}

#[tokio::test]
async fn logindisabled_refuses_the_login_command() {
    let options = FakeImap {
        login_disabled: true,
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let reply = client.ask("1 CAPABILITY", "1 ").await;
    assert!(reply[0].contains("LOGINDISABLED"));
    let login = client.ask("2 LOGIN user password", "2 ").await;
    assert!(login[0].starts_with("2 BAD"));
}

#[tokio::test]
async fn authenticate_plain_and_login() {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    assert_eq!(client.ask("1 AUTHENTICATE PLAIN", "+").await, ["+"]);
    let done = client.ask(&b64("\0user\0password"), "1 ").await;
    assert_eq!(done, ["1 OK Hello friend!"]);
    // RFC 3501 §6.2: AUTHENTICATE is only allowed before a login.
    let again = client.ask("2 AUTHENTICATE LOGIN", "2 ").await;
    assert!(again[0].starts_with("2 BAD"));
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    client.ask("2 AUTHENTICATE LOGIN", "+").await;
    client.ask(&b64("user"), "+").await;
    let done = client.ask(&b64("nope"), "2 ").await;
    assert!(done[0].starts_with("2 NO"));
}

#[tokio::test]
async fn authenticate_cram_md5_checks_the_digest() {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let challenge = client.ask("1 AUTHENTICATE CRAM-MD5", "+").await;
    let challenge = challenge[0].trim_start_matches("+ ");
    let digest = cram_md5_digest(challenge, "password").unwrap();
    let done = client.ask(&b64(&format!("user {digest}")), "1 ").await;
    assert_eq!(done, ["1 OK Hello friend!"]);
}

// Ported from test_imapCramMD5NoChallenge.js: the server's side.
#[tokio::test]
async fn cram_md5_without_a_challenge_gets_a_tagged_no() {
    let options = FakeImap {
        mechanisms: vec!["CRAM-MD5".into()],
        cram_md5_reply: CramMd5Reply::TaggedNo,
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    client.ask("1 CAPABILITY", "1 ").await;
    let reply = client.ask("2 AUTHENTICATE CRAM-MD5", "2 ").await;
    assert!(reply[0].starts_with("2 NO"));
    assert_eq!(server.commands(), ["CAPABILITY", "AUTHENTICATE CRAM-MD5"]);
}

#[tokio::test]
async fn unadvertised_mechanisms_are_refused() {
    let options = FakeImap {
        mechanisms: vec!["PLAIN".into()],
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    let reply = client.ask("1 AUTHENTICATE CRAM-MD5", "1 ").await;
    assert!(reply[0].starts_with("1 NO"));
}

// Ported from test_imapCramMD5NoChallenge.js: its server says `OK` at once.
#[tokio::test]
async fn cram_md5_can_be_answered_ok_without_a_challenge() {
    let options = FakeImap {
        mechanisms: vec!["CRAM-MD5".into()],
        cram_md5_reply: CramMd5Reply::TaggedOk,
        ..FakeImap::default()
    };
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    assert_eq!(client.ask("1 AUTHENTICATE CRAM-MD5", "1 ").await, ["1 OK"]);
}

#[tokio::test]
async fn sign_in_attempts_record_the_user_name_only() {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    greeted(&mut client).await;
    client.ask("1 LOGIN alice secret", "1 ").await;
    client.ask("2 AUTHENTICATE PLAIN", "+").await;
    client.ask(&b64("\0bob\0secret"), "2 ").await;
    assert_eq!(server.usernames(), ["alice", "bob"]);
}
