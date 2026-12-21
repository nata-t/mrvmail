use std::io;

use mrv_net::{CertProblem, TlsError};

/// Why one probe found no usable server.
#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    /// The certificate was refused; with its fingerprint for the UI.
    #[error("{0}")]
    Cert(CertProblem),

    /// The server can't be reached, or hung up early.
    #[error("couldn't talk to the server: {0}")]
    Io(#[from] io::Error),

    /// No complete answer within the guess timeout.
    #[error("the server didn't answer in time")]
    Timeout,

    /// The first line isn't an IMAP or SMTP greeting.
    #[error("not a mail server greeting: {0:?}")]
    Greeting(String),

    /// A STARTTLS try, but the server doesn't offer `STARTTLS`
    /// (`_hasSTARTTLS`).
    #[error("the server doesn't offer STARTTLS")]
    StartTlsMissing,
}

impl From<TlsError> for ProbeError {
    fn from(error: TlsError) -> Self {
        match error {
            TlsError::Cert(problem) => Self::Cert(problem),
            TlsError::Io(error) => Self::Io(error),
            other => Self::Io(io::Error::other(other)),
        }
    }
}

/// Why guessing found no server.
#[derive(Debug, thiserror::Error)]
pub enum GuessError {
    /// Every try failed (`cannot-find-server-error`).
    #[error("no server answered on the usual host names and ports")]
    NotFound,

    /// The caller cancelled guessing.
    #[error("guessing was cancelled")]
    Cancelled,
}
