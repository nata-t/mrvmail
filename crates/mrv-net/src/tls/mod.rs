//! TLS for the mail protocols: connections checked by the operating
//! system's verifier, with per-server pinning of a certificate the user
//! chose to trust (decision 0025).

mod connector;
mod fingerprint;
mod problem;
mod verifier;

pub use connector::{TlsPolicy, TlsStream, connect_tls, upgrade_starttls};
pub use fingerprint::{BadFingerprint, Fingerprint};
pub use problem::{CertProblem, CertProblemKind, TlsError};
