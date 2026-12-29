use mrv_imap::ImapError;
use mrv_store::StoreError;

/// Why a backend call failed. The supervisor (8.6.5) turns these into
/// account states: a refused login is `NeedsAuth`, anything else `Offline`.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    /// The IMAP client failed: network, TLS, a refused command, a lost
    /// session.
    #[error(transparent)]
    Imap(#[from] ImapError),

    /// The server has no folder at this path (`STATUS` said `NO`).
    #[error("no folder {0} on the server")]
    NoSuchFolder(String),

    /// The server's reply couldn't be understood.
    #[error("unexpected reply: {0}")]
    Protocol(String),

    /// This backend (or this server) can't do that; the sync planner picks
    /// another way. Holds the method name.
    #[error("the server can't {0}")]
    Unsupported(&'static str),
}

impl BackendError {
    /// The sign-in was refused: a new password or grant is needed, not a
    /// retry.
    #[must_use]
    pub fn is_auth(&self) -> bool {
        matches!(self, Self::Imap(ImapError::Auth))
    }
}

/// Why a sync step failed: the server, or the store.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error(transparent)]
    Backend(#[from] BackendError),

    #[error(transparent)]
    Store(#[from] StoreError),

    /// An incremental sync was asked for a folder that was never synced.
    #[error("folder {} has no sync state yet", .0.0)]
    NoSyncState(mrv_types::FolderId),

    /// No such message row.
    #[error("no message {}", .0.0)]
    UnknownMessage(mrv_types::MessageId),

    /// The account has no running server connection to fetch from.
    #[error("account {} has no server to fetch from", .0.0)]
    NoBackend(mrv_types::AccountId),

    /// Ingest refused or failed on a fetched message.
    #[error(transparent)]
    Mailbox(#[from] mrv_mailbox::MailboxError),
}
