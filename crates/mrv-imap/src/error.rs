use std::io;

use mrv_net::TlsError;

/// Why an IMAP operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ImapError {
    /// The server couldn't be reached, or the connection broke.
    #[error("network error: {0}")]
    Network(#[from] io::Error),

    /// TLS couldn't be set up, or the certificate was refused.
    #[error(transparent)]
    Tls(#[from] TlsError),

    /// STARTTLS is required but the server doesn't offer it, or refused it.
    /// The client never falls back to plain text
    /// (`test_imapStartTLS.js`, `test_starttlsFailure.js`).
    #[error("the server doesn't offer STARTTLS")]
    StartTlsUnavailable,

    /// A tagged `NO`.
    #[error("the server said NO: {text}")]
    No { text: String },

    /// A tagged `BAD`.
    #[error("the server said BAD: {text}")]
    Bad { text: String },

    /// IDLE was answered with a tagged `NO` or `BAD`: treat the server as
    /// one without IDLE (`nsImapProtocol::Idle`). The connection still works.
    #[error("the server refused IDLE: {text}")]
    IdleRejected { text: String },

    /// The server sent `BYE` and is closing the connection.
    #[error("the server closed the connection")]
    Bye,

    /// The login was refused for every mechanism tried.
    #[error("the login was refused")]
    Auth,

    /// The login was refused with `[UNAVAILABLE]` (RFC 5530): the server is
    /// busy or a part of it is down, so the password isn't the problem and
    /// no other mechanism is tried (`fServerUnavailable`).
    #[error("the server is unavailable: {text}")]
    Unavailable { text: String },

    /// The server broke the protocol: a bad greeting, an unparsable
    /// response, a reply to a command we didn't send.
    #[error("protocol error: {0}")]
    Protocol(String),

    /// No answer in time.
    #[error("the server didn't answer in time")]
    Timeout,
}

impl ImapError {
    pub(crate) fn protocol(what: impl Into<String>) -> Self {
        Self::Protocol(what.into())
    }
}
