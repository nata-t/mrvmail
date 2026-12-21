use mrv_store::StoreError;
use mrv_types::ServerId;

use crate::CredentialError;

/// Errors from account operations.
#[derive(Debug, thiserror::Error)]
pub enum AccountsError {
    #[error(transparent)]
    Store(#[from] StoreError),

    /// An email address without exactly one `@`, or with an empty side.
    #[error("not an email address: {0:?}")]
    InvalidAddress(String),

    /// The sender name is empty (`replaceVariables` requires one).
    #[error("the name is empty")]
    EmptyName,

    /// A config to save still has a placeholder or an empty host, port or
    /// username.
    #[error("the server settings are incomplete")]
    IncompleteConfig,

    /// The system keychain couldn't store or read a secret.
    #[error(transparent)]
    Credentials(#[from] CredentialError),

    /// No server has this ID.
    #[error("no server {0:?}")]
    UnknownServer(ServerId),
}
