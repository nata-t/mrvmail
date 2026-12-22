use std::{fmt, io};

use tokio_rustls::rustls::{self, CertificateError};

use super::Fingerprint;

/// What is wrong with a server's certificate (Thunderbird's cert error
/// classes in `GuessConfig.sys.mjs` `SSLErrorHandler`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertProblemKind {
    /// No trusted authority signed it, such as a self-signed certificate
    /// (`ERROR_UNTRUSTED`).
    Untrusted,
    /// Out of its validity dates (`ERROR_TIME`).
    Expired,
    /// Made for another host name (`ERROR_MISMATCH`). Never overridable.
    HostMismatch,
}

impl CertProblemKind {
    /// The kind for a failed verification.
    pub(crate) fn of(error: &rustls::Error) -> Self {
        let rustls::Error::InvalidCertificate(error) = error else {
            return Self::Untrusted;
        };
        match error {
            CertificateError::Expired
            | CertificateError::ExpiredContext { .. }
            | CertificateError::NotValidYet
            | CertificateError::NotValidYetContext { .. } => Self::Expired,
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
                Self::HostMismatch
            }
            _ => Self::Untrusted,
        }
    }
}

// ANCHOR: cert_problem
/// A certificate the normal checks refused, with the fingerprint the UI
/// shows so the user can decide to trust it (decision 0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CertProblem {
    pub kind: CertProblemKind,
    pub sha256: Fingerprint,
}

impl CertProblem {
    /// The user may trust this certificate by pinning it: true for
    /// untrusted and expired ones, never for a host mismatch
    /// (`_processResult` drops `ERROR_MISMATCH`).
    #[must_use]
    pub fn is_overridable(&self) -> bool {
        self.kind != CertProblemKind::HostMismatch
    }
}
// ANCHOR_END: cert_problem

impl fmt::Display for CertProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.kind {
            CertProblemKind::Untrusted => "isn't from a trusted authority",
            CertProblemKind::Expired => "is outside its validity dates",
            CertProblemKind::HostMismatch => "was made for another host",
        };
        write!(f, "the certificate {what} (SHA-256 {})", self.sha256)
    }
}

/// Why a TLS connection couldn't be set up.
#[derive(Debug, thiserror::Error)]
pub enum TlsError {
    /// The certificate was refused; the UI may offer to trust it.
    #[error("{0}")]
    Cert(CertProblem),

    // ANCHOR: not_tls
    /// The server answered the handshake with something that isn't TLS,
    /// such as a plain `220` or `* OK` greeting: this port expects STARTTLS
    /// or no encryption (rustls `InvalidMessage`, e.g. `InvalidContentType`).
    #[error("the server doesn't use SSL/TLS on this port")]
    NotTls,
    // ANCHOR_END: not_tls
    /// The host isn't a valid DNS name or IP address.
    #[error("not a host name: {0:?}")]
    InvalidHost(String),

    /// TLS settings or the system's trusted roots couldn't be loaded.
    #[error("couldn't set up TLS: {0}")]
    Setup(#[source] rustls::Error),

    /// The connection failed or the handshake broke for another reason.
    #[error(transparent)]
    Io(#[from] io::Error),
}
