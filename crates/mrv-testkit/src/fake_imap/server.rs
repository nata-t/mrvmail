use std::io;
use std::sync::{Arc, Mutex};

use super::extensions::{IdleHub, ImapExtension};
use super::faults::Faults;
use super::handler::serve;
use super::model::FakeDaemon;
use super::transcript::Transcript;
use crate::fake_server::{Credentials, DEFAULT_CERT_NAMES, FakeCert, FakeServer, TlsMode, listen};

/// The account every connection of one fake server shares; keep a clone to
/// add mailboxes and messages while tests run (`ImapDaemon`).
pub type SharedDaemon = Arc<Mutex<FakeDaemon>>;

/// How the server answers `AUTHENTICATE CRAM-MD5`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CramMd5Reply {
    /// A `+` challenge, as RFC 2195 says.
    #[default]
    Challenge,
    /// A tagged `NO` and no challenge.
    TaggedNo,
    /// A tagged `OK` and no challenge, the broken server of
    /// `test_imapCramMD5NoChallenge.js`: a client must not take it as a login.
    TaggedOk,
}

// ANCHOR: fake_imap
/// The settings of a fake IMAP server; [`FakeImap::start`] runs it.
#[derive(Clone)]
pub struct FakeImap {
    pub tls: TlsMode,
    /// The certificate for TLS; a fresh one for `localhost` and 127.0.0.1
    /// when `None`.
    pub cert: Option<FakeCert>,
    /// The only user and password it accepts.
    pub accepted: Credentials,
    /// The `AUTH=` mechanisms it advertises and speaks, in this order
    /// (`kAuthSchemes`).
    pub mechanisms: Vec<String>,
    /// Advertise `LOGINDISABLED` and refuse the `LOGIN` command.
    pub login_disabled: bool,
    pub cram_md5_reply: CramMd5Reply,
    /// The first line sent, such as `* BYE …` or `* PREAUTH …` for tests.
    pub greeting: String,
    /// The extensions mixed in, in order; see [`FakeImap::extension`].
    pub extensions: Vec<Arc<dyn ImapExtension>>,
    pub daemon: SharedDaemon,
    /// Every line read and written, for [`Transcript::guard`].
    pub transcript: Transcript,
    /// The misbehaviors armed on this server; keep a clone to arm them
    /// while a test runs.
    pub faults: Faults,
    /// What the idling sessions are told; keep a clone to drive IDLE tests.
    pub idle: IdleHub,
}
// ANCHOR_END: fake_imap

impl Default for FakeImap {
    fn default() -> Self {
        Self {
            tls: TlsMode::Plain,
            cert: None,
            accepted: Credentials::default(),
            mechanisms: ["CRAM-MD5", "PLAIN", "LOGIN"].map(String::from).to_vec(),
            login_disabled: false,
            cram_md5_reply: CramMd5Reply::Challenge,
            greeting: "* OK IMAP4rev1 Fakeserver started up".to_owned(),
            extensions: Vec::new(),
            daemon: SharedDaemon::default(),
            transcript: Transcript::default(),
            faults: Faults::default(),
            idle: IdleHub::default(),
        }
    }
}

impl FakeImap {
    /// A plain server with the defaults and the given TLS mode.
    #[must_use]
    pub fn with_tls(tls: TlsMode) -> Self {
        Self {
            tls,
            ..Self::default()
        }
    }

    /// Mixes in an extension (`mixinExtension`): it advertises its
    /// capabilities and sees each command before the base handlers.
    #[must_use]
    pub fn extension(mut self, extension: impl ImapExtension + 'static) -> Self {
        self.extensions.push(Arc::new(extension));
        self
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
