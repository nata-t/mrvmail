use std::io;

use mrv_net::{CertProblem, TlsError};

// ANCHOR: verify_error
/// Why a login couldn't be proven. None of these ever holds the password:
/// it only travels inside the tokens written to the connection.
#[derive(Debug, thiserror::Error)]
pub enum VerifyError {
    /// Every allowed mechanism was refused: a wrong username or password,
    /// or no mechanism both sides speak.
    #[error("the server refused the username or password")]
    AuthFailed,

    /// STARTTLS is required, but the server doesn't offer or refuses it
    /// (`smtp-starttls-failed`).
    #[error("the server doesn't offer STARTTLS")]
    StartTlsMissing,

    /// The certificate was refused; the UI may offer to trust it.
    #[error("{0}")]
    Cert(CertProblem),

    /// The server can't be reached, hung up, or doesn't speak the protocol.
    #[error("couldn't talk to the server: {0}")]
    Network(#[source] io::Error),

    /// No complete login within the time limit.
    #[error("the server didn't answer in time")]
    Timeout,
}
// ANCHOR_END: verify_error

impl VerifyError {
    /// A reply that breaks the protocol, such as a missing greeting.
    pub(crate) fn protocol(what: &str) -> Self {
        Self::Network(io::Error::new(io::ErrorKind::InvalidData, what.to_owned()))
    }
}

impl From<io::Error> for VerifyError {
    fn from(error: io::Error) -> Self {
        Self::Network(error)
    }
}

impl From<TlsError> for VerifyError {
    fn from(error: TlsError) -> Self {
        match error {
            TlsError::Cert(problem) => Self::Cert(problem),
            TlsError::Io(error) => Self::Network(error),
            other => Self::Network(io::Error::other(other)),
        }
    }
}
