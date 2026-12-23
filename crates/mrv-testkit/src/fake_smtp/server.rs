use std::io;
use std::sync::Arc;

use super::auth_handler::serve;
use crate::fake_server::{
    Credentials, DEFAULT_CERT_NAMES, FakeCert, FakeServer, OAuthLogins, TlsMode, listen,
};

/// The settings of a fake SMTP server; [`FakeSmtp::start`] runs it.
#[derive(Clone)]
pub struct FakeSmtp {
    pub tls: TlsMode,
    /// The certificate for TLS; a fresh one for `localhost` and 127.0.0.1
    /// when `None`.
    pub cert: Option<FakeCert>,
    /// The only user and password it accepts.
    pub accepted: Credentials,
    /// The mechanisms on the `250-AUTH` line, in this order (`kAuthSchemes`).
    /// Empty: no `AUTH` line at all.
    pub mechanisms: Vec<String>,
    /// Accept `OAuth2` tokens for `XOAUTH2` / `OAUTHBEARER` (list them in
    /// `mechanisms` too).
    pub oauth: Option<OAuthLogins>,
}

impl Default for FakeSmtp {
    fn default() -> Self {
        Self {
            tls: TlsMode::Plain,
            cert: None,
            accepted: Credentials::default(),
            mechanisms: ["CRAM-MD5", "PLAIN", "LOGIN"].map(String::from).to_vec(),
            oauth: None,
        }
    }
}

impl FakeSmtp {
    /// A server with the defaults and the given TLS mode.
    #[must_use]
    pub fn with_tls(tls: TlsMode) -> Self {
        Self {
            tls,
            ..Self::default()
        }
    }

    /// Listens on 127.0.0.1 with a free port.
    ///
    /// # Errors
    ///
    /// When no port is free or the certificate can't be made.
    pub async fn start(self) -> io::Result<FakeServer> {
        let cert = match &self.cert {
            Some(cert) => cert.clone(),
            None => FakeCert::self_signed(&DEFAULT_CERT_NAMES)?,
        };
        let options = Arc::new(self);
        let mode = options.tls;
        listen(cert, mode, move |session| {
            serve(session, Arc::clone(&options))
        })
        .await
    }
}
