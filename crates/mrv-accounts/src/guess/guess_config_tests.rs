use std::sync::{Arc, Mutex};
use std::time::Instant;

use mrv_types::CancelToken;

use super::*;
use crate::HostTry;
use crate::guess::fake_hosts::FakeHosts;
use crate::guess::{GuessOptions, TryProgress};

fn guesser(fakes: &FakeHosts) -> Guesser<&mrv_net::testing::MapDialer> {
    Guesser::new(&fakes.dialer, GuessOptions::default(), CancelToken::new())
}

fn summary(server: &ServerConfig) -> (Protocol, &str, u16, Security) {
    (
        server.protocol,
        server.host.as_str(),
        server.port,
        server.security,
    )
}

fn assert_cram_then_password(server: &ServerConfig) {
    assert_eq!(server.auth, AuthMethod::CramMd5);
    assert_eq!(server.auth_alternatives, [AuthMethod::Password]);
}

// Ported from test_guessConfig.js testGuessConfig (the POP3 alternative
// joins in Phase 20).
#[tokio::test]
async fn test_guess_config() {
    let fakes = FakeHosts::standard().await;
    let started = Instant::now();
    let config = guess_config(&guesser(&fakes), "test.test", None, Which::Both)
        .await
        .unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(config.source, ConfigSource::Guess);
    assert_eq!(
        summary(&config.incoming),
        (Protocol::Imap, "test.test", 993, Security::Tls)
    );
    assert_cram_then_password(&config.incoming);
    assert_eq!(config.incoming_alternatives, []);
    assert_eq!(
        summary(&config.outgoing),
        (Protocol::Smtp, "test.test", 465, Security::Tls)
    );
    assert_cram_then_password(&config.outgoing);
    assert_eq!(config.outgoing_alternatives, []);
    assert_eq!(config.incoming.username, "%EMAILADDRESS%");
}

// Ported from test_guessConfig.js testGuessConfigKnownSubdomains
#[tokio::test]
async fn test_guess_config_known_subdomains() {
    let fakes = FakeHosts::standard().await.with_known_subdomains().await;
    let config = guess_config(&guesser(&fakes), "test.test", None, Which::Both)
        .await
        .unwrap();
    assert_eq!(
        summary(&config.incoming),
        (Protocol::Imap, "imap.test.test", 993, Security::Tls)
    );
    assert_cram_then_password(&config.incoming);
    assert_eq!(
        summary(&config.outgoing),
        (Protocol::Smtp, "smtp.test.test", 465, Security::Tls)
    );
    assert_cram_then_password(&config.outgoing);
}

// Ported from test_guessConfig.js testGuessConfigExpiredCert
#[tokio::test]
async fn test_guess_config_expired_cert() {
    let fakes = FakeHosts::standard().await;
    let config = guess_config(&guesser(&fakes), "expired.test.test", None, Which::Both)
        .await
        .unwrap();
    let expired = "expired.test.test";
    assert_eq!(
        summary(&config.incoming),
        (Protocol::Imap, expired, 993, Security::Tls)
    );
    assert_cram_then_password(&config.incoming);
    assert_eq!(
        summary(&config.outgoing),
        (Protocol::Smtp, expired, 465, Security::Tls)
    );
    assert_cram_then_password(&config.outgoing);
}

fn oauth_config() -> AccountConfig {
    let mut config = blank_config("example.com");
    config.incoming.auth = AuthMethod::OAuth2;
    config.source = ConfigSource::Ispdb;
    config
}

#[tokio::test]
async fn an_oauth2_config_comes_back_unchanged() {
    let fakes = FakeHosts::standard().await;
    let partial = oauth_config();
    let config = guess_config(
        &guesser(&fakes),
        "test.test",
        Some(partial.clone()),
        Which::Both,
    )
    .await
    .unwrap();
    assert_eq!(config, partial);
    assert_eq!(fakes.dialer.dialed(), []);
}

#[tokio::test]
async fn given_values_are_kept() {
    let fakes = FakeHosts::standard().await;
    let mut partial = blank_config("test.test");
    partial.incoming.host = "starttls.test.test".into();
    partial.incoming.port = 143;
    partial.incoming.security = Security::StartTls;
    partial.incoming.auth = AuthMethod::Password;
    let config = guess_config(
        &guesser(&fakes),
        "test.test",
        Some(partial),
        Which::Incoming,
    )
    .await
    .unwrap();
    let starttls = "starttls.test.test";
    assert_eq!(
        summary(&config.incoming),
        (Protocol::Imap, starttls, 143, Security::StartTls)
    );
    assert_eq!(config.incoming.auth, AuthMethod::Password);
    assert_eq!(config.incoming.auth_alternatives, [AuthMethod::CramMd5]);
    assert_eq!(config.outgoing.host, "", "outgoing wasn't asked for");
    assert!(
        fakes
            .dialer
            .dialed()
            .iter()
            .all(|(host, _)| host == starttls)
    );
}

#[tokio::test]
async fn ssl_only_skips_plain_servers() {
    let fakes = FakeHosts::standard().await;
    let mut partial = blank_config("test.test");
    partial.outgoing.host = "test.test".into();
    partial.outgoing.port = 587;
    partial.outgoing.security = Security::None;
    let mut cx = guesser(&fakes);
    let plain = guess_config(&cx, "test.test", Some(partial.clone()), Which::Outgoing).await;
    assert_eq!(plain.unwrap().outgoing.security, Security::None);
    cx.options.ssl_only = true;
    let refused = guess_config(&cx, "test.test", Some(partial), Which::Outgoing).await;
    assert!(matches!(refused, Err(GuessError::NotFound)));
}

#[tokio::test]
async fn nothing_found_is_an_error() {
    let fakes = FakeHosts::standard().await;
    let result = guess_config(&guesser(&fakes), "nothing.test", None, Which::Both).await;
    assert!(matches!(result, Err(GuessError::NotFound)));
}

#[tokio::test]
async fn whitespace_in_the_domain_is_dropped() {
    let fakes = FakeHosts::standard().await;
    let config = guess_config(&guesser(&fakes), " test .test ", None, Which::Outgoing)
        .await
        .unwrap();
    assert_eq!(config.outgoing.host, "test.test");
    assert_eq!(config.domains, ["test.test"]);
}

#[tokio::test]
async fn progress_hears_each_try_as_it_starts() {
    let fakes = FakeHosts::standard().await;
    let started = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&started);
    let progress: TryProgress = Arc::new(move |try_: &HostTry| {
        seen.lock().unwrap().push((try_.host.clone(), try_.port));
    });
    let cx = guesser(&fakes).with_progress(progress);
    guess_config(&cx, "test.test", None, Which::Outgoing)
        .await
        .unwrap();
    let started = started.lock().unwrap().clone();
    assert_eq!(started[0], ("smtp.test.test".to_owned(), 465));
    assert!(started.contains(&("test.test".to_owned(), 465)));
}
