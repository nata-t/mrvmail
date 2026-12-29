//! What a failure means for retrying (10.3.2): try again later, wait for a
//! new sign-in, or stop until the user acts.
use mrv_imap::ImapError;
use mrv_net::TlsError;

use crate::{BackendError, SyncError};

/// How the supervisor treats a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryClass {
    /// The network, a timeout, a `BYE`, a busy server: retry with backoff.
    Transient,
    /// The login was refused: no retries until the account signs in again
    /// (Phase 6/7 re-auth); `AccountNeedsAuth` tells the UI.
    NeedsAuth,
    /// The server's certificate or TLS setup was refused: retrying gives the
    /// same answer, so stop and show the error.
    Fatal,
}

// ANCHOR: classify
/// The retry class of `error`. Anything not known to be permanent is
/// transient: a wrong guess costs a retry, not a dead account.
#[must_use]
pub fn classify(error: &BackendError) -> RetryClass {
    let BackendError::Imap(imap) = error else {
        return RetryClass::Transient;
    };
    match imap {
        ImapError::Auth => RetryClass::NeedsAuth,
        ImapError::Network(_)
        | ImapError::Tls(TlsError::Io(_))
        | ImapError::Timeout
        | ImapError::Bye
        | ImapError::Unavailable { .. }
        | ImapError::No { .. }
        | ImapError::Bad { .. }
        | ImapError::IdleRejected { .. }
        | ImapError::Protocol(_) => RetryClass::Transient,
        ImapError::Tls(_) | ImapError::StartTlsUnavailable => RetryClass::Fatal,
    }
}
// ANCHOR_END: classify

/// [`classify`] for a sync error; store and other local errors are
/// transient.
#[must_use]
pub fn classify_sync(error: &SyncError) -> RetryClass {
    match error {
        SyncError::Backend(backend) => classify(backend),
        _ => RetryClass::Transient,
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use mrv_net::TlsError;

    use super::*;

    fn imap(error: ImapError) -> BackendError {
        BackendError::Imap(error)
    }

    #[test]
    fn classify_table() {
        let refused = io::Error::from(io::ErrorKind::ConnectionRefused);
        let cases = [
            (imap(ImapError::Network(refused)), RetryClass::Transient),
            (imap(ImapError::Timeout), RetryClass::Transient),
            (imap(ImapError::Bye), RetryClass::Transient),
            (
                imap(ImapError::Unavailable {
                    text: "busy".into(),
                }),
                RetryClass::Transient,
            ),
            (
                imap(ImapError::Protocol("out of step".into())),
                RetryClass::Transient,
            ),
            (
                imap(ImapError::Tls(TlsError::Io(
                    io::ErrorKind::BrokenPipe.into(),
                ))),
                RetryClass::Transient,
            ),
            (imap(ImapError::Auth), RetryClass::NeedsAuth),
            (imap(ImapError::Tls(TlsError::NotTls)), RetryClass::Fatal),
            (imap(ImapError::StartTlsUnavailable), RetryClass::Fatal),
            (
                BackendError::NoSuchFolder("Gone".into()),
                RetryClass::Transient,
            ),
            (BackendError::Protocol("odd".into()), RetryClass::Transient),
        ];
        for (error, want) in cases {
            assert_eq!(classify(&error), want, "{error}");
        }
    }
}
