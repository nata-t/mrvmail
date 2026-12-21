//! The fake servers of `test_guessConfig.js` (`ServerTestUtils.createServers`
//! with its `serverDefs`), reached through a `MapDialer` under their made-up
//! host names on the standard ports.

use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{FakeCert, FakeServer, TlsMode};

/// The names on the "valid" certificate; `mitm.test.test` isn't one of them.
const VALID_NAMES: [&str; 6] = [
    "test.test",
    "starttls.test.test",
    "alt.test.test",
    "imap.test.test",
    "smtp.test.test",
    "mail.test.test",
];

/// Running fakes and the dialer that reaches them.
pub(crate) struct FakeHosts {
    pub dialer: MapDialer,
    pub servers: Vec<FakeServer>,
}

async fn imap(tls: TlsMode, cert: &FakeCert) -> FakeServer {
    let options = FakeImap {
        tls,
        cert: Some(cert.clone()),
        ..FakeImap::default()
    };
    options.start().await.unwrap()
}

async fn smtp(tls: TlsMode, cert: &FakeCert) -> FakeServer {
    let options = FakeSmtp {
        tls,
        cert: Some(cert.clone()),
        ..FakeSmtp::default()
    };
    options.start().await.unwrap()
}

impl FakeHosts {
    fn new() -> Self {
        Self {
            dialer: MapDialer::new(),
            servers: Vec::new(),
        }
    }

    fn add(&mut self, server: FakeServer, routes: &[(&str, u16)]) {
        for &(host, port) in routes {
            let dialer = std::mem::take(&mut self.dialer);
            self.dialer = dialer.route(host, port, server.addr());
        }
        self.servers.push(server);
    }

    /// The servers `test_guessConfig.js` sets up in `add_setup`, IMAP and
    /// SMTP only (POP3 joins in Phase 20).
    pub(crate) async fn standard() -> Self {
        let valid = FakeCert::self_signed(&VALID_NAMES).unwrap();
        let expired = FakeCert::expired(&["expired.test.test"]).unwrap();
        let mut hosts = Self::new();
        let imap_tls = [
            ("test.test", 993),
            ("alt.test.test", 993),
            ("mitm.test.test", 993),
        ];
        hosts.add(
            imap(TlsMode::Plain, &valid).await,
            &[("test.test", 143), ("alt.test.test", 143)],
        );
        hosts.add(
            imap(TlsMode::StartTls, &valid).await,
            &[("starttls.test.test", 143)],
        );
        hosts.add(imap(TlsMode::Implicit, &valid).await, &imap_tls);
        hosts.add(
            imap(TlsMode::Implicit, &expired).await,
            &[("expired.test.test", 993)],
        );
        hosts.add(
            smtp(TlsMode::Plain, &valid).await,
            &[("test.test", 587), ("alt.test.test", 587)],
        );
        hosts.add(
            smtp(TlsMode::StartTls, &valid).await,
            &[("starttls.test.test", 587)],
        );
        hosts.add(
            smtp(TlsMode::Implicit, &valid).await,
            &[("test.test", 465), ("alt.test.test", 465)],
        );
        hosts.add(
            smtp(TlsMode::Implicit, &expired).await,
            &[("expired.test.test", 465)],
        );
        hosts
    }

    /// Adds TLS servers on the well-known subdomains
    /// (`testGuessConfigKnownSubdomains`).
    pub(crate) async fn with_known_subdomains(mut self) -> Self {
        let valid = FakeCert::self_signed(&VALID_NAMES).unwrap();
        self.add(
            imap(TlsMode::Implicit, &valid).await,
            &[("imap.test.test", 993)],
        );
        self.add(
            smtp(TlsMode::Implicit, &valid).await,
            &[("smtp.test.test", 465)],
        );
        self
    }
}
