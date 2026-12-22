use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::{FakeCert, FakeServer, TlsMode};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};

use super::*;
use crate::tls::{CertProblem, CertProblemKind};

async fn imaps(cert: Option<FakeCert>) -> FakeServer {
    let options = FakeImap {
        tls: TlsMode::Implicit,
        cert,
        ..FakeImap::default()
    };
    options.start().await.unwrap()
}

async fn handshake(
    server: &FakeServer,
    host: &str,
    policy: TlsPolicy,
) -> Result<TlsStream, TlsError> {
    let stream = TcpStream::connect(server.addr()).await.unwrap();
    upgrade_starttls(stream, host, policy).await
}

fn pinned(server: &FakeServer) -> TlsPolicy {
    TlsPolicy::Pinned {
        sha256: Fingerprint(server.cert().sha256()),
    }
}

fn problem(result: Result<TlsStream, TlsError>) -> CertProblem {
    match result {
        Err(TlsError::Cert(problem)) => problem,
        Err(other) => panic!("expected a certificate problem, got {other}"),
        Ok(_) => panic!("expected a certificate problem, got a connection"),
    }
}

async fn first_line<S: AsyncRead + Unpin>(stream: S) -> String {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).await.unwrap();
    line
}

#[tokio::test]
async fn a_self_signed_cert_is_untrusted_with_its_fingerprint() {
    let server = imaps(None).await;
    let problem = problem(handshake(&server, "localhost", TlsPolicy::Verify).await);
    assert_eq!(problem.kind, CertProblemKind::Untrusted);
    assert_eq!(problem.sha256, Fingerprint::of(server.cert().der()));
    assert!(problem.is_overridable());
}

#[tokio::test]
async fn a_pinned_cert_connects() {
    let server = imaps(None).await;
    let stream = handshake(&server, "localhost", pinned(&server))
        .await
        .unwrap();
    assert!(first_line(stream).await.starts_with("* OK IMAP4rev1"));
}

#[tokio::test]
async fn another_pin_does_not_help() {
    let server = imaps(None).await;
    let other = TlsPolicy::Pinned {
        sha256: Fingerprint([7; 32]),
    };
    let problem = problem(handshake(&server, "localhost", other).await);
    assert_eq!(problem.kind, CertProblemKind::Untrusted);
}

// Ported from test_guessConfig.js testSocketUtilIMAPMistmatchedCert1 and 2:
// a mismatch is reported and can never be overridden.
#[tokio::test]
async fn a_wrong_host_name_is_a_mismatch_even_when_pinned() {
    let server = imaps(None).await;
    let unpinned = problem(handshake(&server, "mitm.test.test", TlsPolicy::Verify).await);
    assert_eq!(unpinned.kind, CertProblemKind::HostMismatch);
    assert!(!unpinned.is_overridable());
    let pinned = problem(handshake(&server, "mitm.test.test", pinned(&server)).await);
    assert_eq!(pinned.kind, CertProblemKind::HostMismatch);
}

// Ported from test_guessConfig.js testSocketUtilIMAPExpiredCert1 and 2.
#[tokio::test]
async fn an_expired_cert_is_reported_then_accepted_when_pinned() {
    let server = imaps(Some(FakeCert::expired(&["localhost"]).unwrap())).await;
    let problem = problem(handshake(&server, "localhost", TlsPolicy::Verify).await);
    assert_eq!(problem.kind, CertProblemKind::Expired);
    let stream = handshake(&server, "localhost", pinned(&server))
        .await
        .unwrap();
    assert!(first_line(stream).await.starts_with("* OK"));
}

#[tokio::test]
async fn starttls_upgrades_an_open_connection() {
    let server = FakeImap::with_tls(TlsMode::StartTls).start().await.unwrap();
    let mut plain = BufReader::new(TcpStream::connect(server.addr()).await.unwrap());
    let mut line = String::new();
    plain.read_line(&mut line).await.unwrap();
    plain.get_mut().write_all(b"1 STARTTLS\r\n").await.unwrap();
    line.clear();
    plain.read_line(&mut line).await.unwrap();
    assert!(line.starts_with("1 OK"));
    let mut tls = upgrade_starttls(plain.into_inner(), "localhost", pinned(&server))
        .await
        .unwrap();
    tls.write_all(b"2 CAPABILITY\r\n").await.unwrap();
    let capability = first_line(tls).await;
    assert!(capability.starts_with("* CAPABILITY") && !capability.contains("STARTTLS"));
}

#[tokio::test]
async fn connect_tls_dials_the_host() {
    let server = imaps(None).await;
    let port = server.addr().port();
    let stream = connect_tls("127.0.0.1", port, pinned(&server))
        .await
        .unwrap();
    assert!(first_line(stream).await.starts_with("* OK"));
}

#[tokio::test]
async fn a_bad_host_name_is_refused_before_connecting() {
    let server = imaps(None).await;
    let result = handshake(&server, "not a host", TlsPolicy::Verify).await;
    assert!(matches!(result, Err(TlsError::InvalidHost(_))));
}

#[tokio::test]
async fn a_plain_text_server_is_not_tls() {
    let server = FakeImap::with_tls(TlsMode::Plain).start().await.unwrap();
    let port = server.addr().port();
    let result = connect_tls("127.0.0.1", port, TlsPolicy::Verify).await;
    assert!(
        matches!(result, Err(TlsError::NotTls)),
        "{:?}",
        result.err()
    );
}
