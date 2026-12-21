use std::time::Instant;

use mrv_net::CertProblemKind;
use mrv_net::testing::MapDialer;
use mrv_types::{Protocol, Security};

use super::*;
use crate::guess::fake_hosts::FakeHosts;
use crate::guess::{
    DEFAULT_GUESS_TIMEOUT, all_tries, incoming_hostnames, incoming_try_order, outgoing_try_order,
};

const BOTH: [AuthMethod; 2] = [AuthMethod::CramMd5, AuthMethod::Password];

fn hosts(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

async fn detect(fakes: &FakeHosts, tries: &[HostTry]) -> Result<Detected, GuessError> {
    let detector = HostDetector::new(&fakes.dialer, DEFAULT_GUESS_TIMEOUT);
    detector.run(tries, &CancelToken::new()).await
}

fn order(protocol: Protocol, security: Option<Security>, port: Option<u16>) -> Vec<HostTry> {
    match protocol {
        Protocol::Imap => incoming_try_order(security, port),
        Protocol::Smtp => outgoing_try_order(security, port),
    }
}

/// `subtestHostDetectorGivenValues`: only the given host, port and
/// encryption are tried.
async fn given_values(protocol: Protocol, host: &str, security: Security, port: u16) {
    let fakes = FakeHosts::standard().await;
    let tries = all_tries(
        &hosts(&[host]),
        &order(protocol, Some(security), Some(port)),
        false,
    );
    let found = detect(&fakes, &tries).await.unwrap().best;
    assert_eq!((found.try_.host.as_str(), found.try_.port), (host, port));
    assert_eq!(found.try_.security, security);
    assert_eq!(found.auth_methods, BOTH);
}

// Ported from test_guessConfig.js testHostDetectorGivenValuesIMAP,
// …IMAPStartTLS and …IMAPSecure (the POP3 variants join in Phase 20).
#[tokio::test]
async fn test_host_detector_given_values_imap() {
    given_values(Protocol::Imap, "test.test", Security::None, 143).await;
    given_values(
        Protocol::Imap,
        "starttls.test.test",
        Security::StartTls,
        143,
    )
    .await;
    given_values(Protocol::Imap, "test.test", Security::Tls, 993).await;
}

// Ported from test_guessConfig.js testHostDetectorGivenValuesSMTP,
// …SMTPStartTLS and …SMTPSecure.
#[tokio::test]
async fn test_host_detector_given_values_smtp() {
    given_values(Protocol::Smtp, "test.test", Security::None, 587).await;
    given_values(
        Protocol::Smtp,
        "starttls.test.test",
        Security::StartTls,
        587,
    )
    .await;
    given_values(Protocol::Smtp, "test.test", Security::Tls, 465).await;
}

/// `subtestHostDetectorAuto` and `…AlternateHostname`: everything is
/// detected; the fakes' self-signed certificate is kept as the problem.
async fn auto(protocol: Protocol, names: &[&str], expected: (&str, u16)) {
    let fakes = FakeHosts::standard().await;
    let tries = all_tries(&hosts(names), &order(protocol, None, None), false);
    let detected = detect(&fakes, &tries).await.unwrap();
    let found = &detected.best;
    assert_eq!((found.try_.host.as_str(), found.try_.port), expected);
    assert_eq!(found.try_.security, Security::Tls);
    assert_eq!(found.auth_methods, BOTH);
    assert_eq!(
        detected.cert_problem().map(|p| p.kind),
        Some(CertProblemKind::Untrusted)
    );
    assert_eq!(detected.alternatives, []);
}

// Ported from test_guessConfig.js testHostDetectorAutoIMAP and …AutoSMTP
#[tokio::test]
async fn test_host_detector_auto() {
    auto(Protocol::Imap, &["test.test"], ("test.test", 993)).await;
    auto(Protocol::Smtp, &["test.test"], ("test.test", 465)).await;
}

// Ported from test_guessConfig.js testHostDetectorAlternateHostnameIMAP and
// …SMTP (the POP3 variant joins in Phase 20).
#[tokio::test]
async fn test_host_detector_alternate_hostname() {
    let names = ["bad.test.test", "alt.test.test", "test.test"];
    auto(Protocol::Imap, &names, ("alt.test.test", 993)).await;
    auto(Protocol::Smtp, &names, ("alt.test.test", 465)).await;
}

// Ported from test_guessConfig.js testGuessConfigKnownSubdomains, at the
// detector: `imap.<d>` beats `<d>`.
#[tokio::test]
async fn test_host_detector_known_subdomains() {
    let fakes = FakeHosts::standard().await.with_known_subdomains().await;
    let tries = all_tries(
        &incoming_hostnames("test.test"),
        &incoming_try_order(None, None),
        false,
    );
    let found = detect(&fakes, &tries).await.unwrap().best;
    assert_eq!(
        (found.try_.host.as_str(), found.try_.port),
        ("imap.test.test", 993)
    );
}

// Ported from test_guessConfig.js testGuessConfigExpiredCert, at the
// detector: the expired server is found, with the problem kept for the UI.
#[tokio::test]
async fn test_host_detector_expired_cert() {
    let fakes = FakeHosts::standard().await;
    for (protocol, port) in [(Protocol::Imap, 993), (Protocol::Smtp, 465)] {
        let tries = all_tries(
            &hosts(&["expired.test.test"]),
            &order(protocol, None, None),
            false,
        );
        let detected = detect(&fakes, &tries).await.unwrap();
        assert_eq!(detected.best.try_.port, port);
        let problem = detected.cert_problem().unwrap();
        assert_eq!(problem.kind, CertProblemKind::Expired);
        assert_eq!(problem.sha256.0, fakes.servers[3].cert().sha256());
    }
}

// Ported from test_guessConfig.js testSocketUtilIMAPMistmatchedCert2: a
// mismatch fails the try instead of being kept.
#[tokio::test]
async fn a_host_mismatch_is_never_detected() {
    let fakes = FakeHosts::standard().await;
    let tries = all_tries(
        &hosts(&["mitm.test.test"]),
        &incoming_try_order(None, None),
        false,
    );
    assert!(matches!(
        detect(&fakes, &tries).await,
        Err(GuessError::NotFound)
    ));
}

#[tokio::test]
async fn guessing_against_the_fakes_takes_under_two_seconds() {
    let fakes = FakeHosts::standard().await.with_known_subdomains().await;
    let started = Instant::now();
    let incoming = all_tries(
        &incoming_hostnames("test.test"),
        &incoming_try_order(None, None),
        false,
    );
    let outgoing = all_tries(
        &hosts(&["smtp.test.test"]),
        &outgoing_try_order(None, None),
        false,
    );
    let (incoming, outgoing) = tokio::join!(detect(&fakes, &incoming), detect(&fakes, &outgoing));
    assert!(incoming.is_ok() && outgoing.is_ok());
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "took {:?}",
        started.elapsed()
    );
}

#[tokio::test(start_paused = true)]
async fn tries_start_a_hundred_milliseconds_apart() {
    let dialer = MapDialer::new();
    let tries = all_tries(
        &hosts(&["nowhere.test"]),
        &outgoing_try_order(None, None),
        false,
    );
    let started = tokio::time::Instant::now();
    let detector = HostDetector::new(&dialer, DEFAULT_GUESS_TIMEOUT);
    let result = detector.run(&tries, &CancelToken::new()).await;
    assert!(matches!(result, Err(GuessError::NotFound)));
    assert_eq!(started.elapsed(), STAGGER * 4);
    let ports: Vec<u16> = dialer.dialed().iter().map(|(_, port)| *port).collect();
    assert_eq!(ports, [465, 587, 25, 587, 25]);
}

#[tokio::test]
async fn a_cancelled_detector_stops() {
    let fakes = FakeHosts::standard().await;
    let tries = all_tries(
        &hosts(&["test.test"]),
        &incoming_try_order(None, None),
        false,
    );
    let cancel = CancelToken::new();
    cancel.cancel();
    let detector = HostDetector::new(&fakes.dialer, DEFAULT_GUESS_TIMEOUT);
    assert!(matches!(
        detector.run(&tries, &cancel).await,
        Err(GuessError::Cancelled)
    ));
}
