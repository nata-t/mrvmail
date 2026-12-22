use std::io;
use std::sync::Arc;

use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{self, ClientConfig};

use super::verifier::{PinningVerifier, provider};
use super::{Fingerprint, TlsError};

/// A TLS connection to a mail server.
pub type TlsStream = tokio_rustls::client::TlsStream<TcpStream>;

// ANCHOR: tls_policy
/// Which certificates a connection accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TlsPolicy {
    /// Only what the operating system's verifier accepts.
    #[default]
    Verify,
    /// Also this exact certificate when it is untrusted or expired, as long
    /// as it names the host (decision 0025, `tls.<role>.pinned_sha256`).
    Pinned { sha256: Fingerprint },
}
// ANCHOR_END: tls_policy

impl TlsPolicy {
    fn pinned(self) -> Option<Fingerprint> {
        match self {
            Self::Verify => None,
            Self::Pinned { sha256 } => Some(sha256),
        }
    }
}

/// Connects to `host:port` and starts TLS at once (IMAPS 993, SMTPS 465).
///
/// # Errors
///
/// [`TlsError::Cert`] when the certificate is refused, with its fingerprint;
/// [`TlsError::NotTls`] when the server answers in plain text;
/// [`TlsError::Io`] when the server can't be reached or the handshake fails.
pub async fn connect_tls(host: &str, port: u16, policy: TlsPolicy) -> Result<TlsStream, TlsError> {
    let stream = TcpStream::connect((host, port)).await?;
    upgrade_starttls(stream, host, policy).await
}

// ANCHOR: upgrade_starttls
/// Starts TLS on a connection that is already open: after `STARTTLS` was
/// accepted, or right away on a stream the caller dialed for implicit TLS.
/// The certificate must name `host`.
///
/// # Errors
///
/// As [`connect_tls`], plus [`TlsError::InvalidHost`] for a bad `host`.
pub async fn upgrade_starttls(
    stream: TcpStream,
    host: &str,
    policy: TlsPolicy,
) -> Result<TlsStream, TlsError> {
    let name = ServerName::try_from(host.to_owned())
        .map_err(|_| TlsError::InvalidHost(host.to_owned()))?;
    let verifier = Arc::new(PinningVerifier::new(policy.pinned()).map_err(TlsError::Setup)?);
    let config = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(TlsError::Setup)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::clone(&verifier) as _)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(config));
    connector
        .connect(name, stream)
        .await
        .map_err(|error| refused(&verifier, error))
}
// ANCHOR_END: upgrade_starttls

/// The certificate problem the verifier saw, a peer that doesn't speak
/// TLS, or the handshake error.
fn refused(verifier: &PinningVerifier, error: io::Error) -> TlsError {
    if let Some(problem) = verifier.problem() {
        return TlsError::Cert(problem);
    }
    if is_plain_text_reply(&error) {
        return TlsError::NotTls;
    }
    TlsError::Io(error)
}

// ANCHOR: is_plain_text_reply
/// The handshake broke on the server's first bytes, which aren't a TLS
/// record: rustls reports `InvalidMessage` (e.g. `InvalidContentType` for
/// the `2` of `220` or the `*` of `* OK`). Thunderbird only sees a generic
/// network error here.
fn is_plain_text_reply(error: &io::Error) -> bool {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
        .is_some_and(|error| matches!(error, rustls::Error::InvalidMessage(_)))
}
// ANCHOR_END: is_plain_text_reply

#[cfg(test)]
#[path = "connector_tests.rs"]
mod tests;
