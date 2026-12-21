use mrv_net::testing::MapDialer;
use mrv_net::{CertProblemKind, Fingerprint};
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{FakeServer, TlsMode};
use tokio::net::TcpListener;

use super::*;

const TIMEOUT: Duration = Duration::from_secs(10);

fn try_(protocol: Protocol, security: Security, port: u16) -> HostTry {
    HostTry::new(protocol, security, port).on("test.test")
}

fn dialer(server: &FakeServer, port: u16) -> MapDialer {
    MapDialer::new().route("test.test", port, server.addr())
}

fn pinned(server: &FakeServer) -> TlsPolicy {
    TlsPolicy::Pinned {
        sha256: Fingerprint(server.cert().sha256()),
    }
}

const IMAP_REPLY: [&str; 5] = [
    "* OK IMAP4rev1 Fakeserver started up",
    "* CAPABILITY IMAP4rev1 CLIENTID AUTH=CRAM-MD5 AUTH=PLAIN AUTH=LOGIN",
    "1 OK CAPABILITY completed",
    "* BYE IMAP4rev1 Logging out",
    "2 OK LOGOUT completed",
];

// Ported from test_guessConfig.js testSocketUtilIMAP
#[tokio::test]
async fn test_socket_util_imap() {
    let server = FakeImap::default().start().await.unwrap();
    let try_ = try_(Protocol::Imap, Security::None, 143);
    let lines = probe(&dialer(&server, 143), &try_, TlsPolicy::Verify, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(lines, IMAP_REPLY);
}

// Ported from test_guessConfig.js testSocketUtilIMAPStartTLS
#[tokio::test]
async fn test_socket_util_imap_start_tls() {
    let server = FakeImap::with_tls(TlsMode::StartTls).start().await.unwrap();
    let try_ = try_(Protocol::Imap, Security::StartTls, 143);
    let lines = probe(&dialer(&server, 143), &try_, TlsPolicy::Verify, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(
        lines[1],
        IMAP_REPLY[1].replace("CLIENTID", "CLIENTID STARTTLS")
    );
}

#[tokio::test]
async fn a_starttls_try_fails_without_starttls() {
    let server = FakeImap::default().start().await.unwrap();
    let try_ = try_(Protocol::Imap, Security::StartTls, 143);
    let result = probe(&dialer(&server, 143), &try_, TlsPolicy::Verify, TIMEOUT).await;
    assert!(matches!(result, Err(ProbeError::StartTlsMissing)));
}

// Ported from test_guessConfig.js testSocketUtilIMAPSecure, with the fake's
// self-signed certificate: refused first, read once pinned.
#[tokio::test]
async fn test_socket_util_imap_secure() {
    let server = FakeImap::with_tls(TlsMode::Implicit).start().await.unwrap();
    let dialer = dialer(&server, 993);
    let try_ = try_(Protocol::Imap, Security::Tls, 993);
    let Err(ProbeError::Cert(problem)) = probe(&dialer, &try_, TlsPolicy::Verify, TIMEOUT).await
    else {
        panic!("a self-signed certificate is refused");
    };
    assert_eq!(problem.kind, CertProblemKind::HostMismatch);
    let server = FakeImap {
        tls: TlsMode::Implicit,
        cert: Some(mrv_testkit::FakeCert::self_signed(&["test.test"]).unwrap()),
        ..FakeImap::default()
    }
    .start()
    .await
    .unwrap();
    let dialer = self::dialer(&server, 993);
    let untrusted = probe(&dialer, &try_, TlsPolicy::Verify, TIMEOUT).await;
    assert!(matches!(untrusted, Err(ProbeError::Cert(p)) if p.kind == CertProblemKind::Untrusted));
    let lines = probe(&dialer, &try_, pinned(&server), TIMEOUT)
        .await
        .unwrap();
    assert_eq!(lines, IMAP_REPLY);
}

// Ported from test_guessConfig.js testSocketUtilSMTP and SMTPStartTLS
#[tokio::test]
async fn test_socket_util_smtp() {
    let server = FakeSmtp::with_tls(TlsMode::StartTls).start().await.unwrap();
    let dialer = dialer(&server, 587);
    let try_ = try_(Protocol::Smtp, Security::StartTls, 587);
    let lines = probe(&dialer, &try_, TlsPolicy::Verify, TIMEOUT)
        .await
        .unwrap();
    assert_eq!(lines.first().unwrap(), "220 fakeserver ESMTP ready");
    assert!(lines.contains(&"250-STARTTLS".to_owned()));
    assert!(lines.contains(&"250-AUTH CRAM-MD5 PLAIN LOGIN".to_owned()));
    assert_eq!(lines.last().unwrap(), "221 done");
    assert_eq!(server.commands(), ["EHLO", "QUIT"]);
}

#[tokio::test]
async fn an_unreachable_host_fails_at_once() {
    let try_ = try_(Protocol::Imap, Security::None, 143);
    let result = probe(&MapDialer::new(), &try_, TlsPolicy::Verify, TIMEOUT).await;
    assert!(matches!(result, Err(ProbeError::Io(_))));
}

#[tokio::test]
async fn a_silent_server_times_out() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dialer = MapDialer::new().route("test.test", 143, listener.local_addr().unwrap());
    let try_ = try_(Protocol::Imap, Security::None, 143);
    let short = Duration::from_millis(200);
    let result = probe(&dialer, &try_, TlsPolicy::Verify, short).await;
    assert!(matches!(result, Err(ProbeError::Timeout)));
}

#[tokio::test]
async fn an_smtp_server_is_not_an_imap_server() {
    let server = FakeSmtp::default().start().await.unwrap();
    let try_ = try_(Protocol::Imap, Security::None, 143);
    let result = probe(&dialer(&server, 143), &try_, TlsPolicy::Verify, TIMEOUT).await;
    assert!(matches!(result, Err(ProbeError::Greeting(_))));
}
