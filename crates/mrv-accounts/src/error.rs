use mrv_store::StoreError;
use mrv_types::{AccountId, ServerId, ServerRole};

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

    /// An account already signs in to this incoming server as this user
    /// (`checkIncomingServerAlreadyExists`).
    #[error("this account already exists")]
    AlreadyExists,

    /// No server has this ID.
    #[error("no server {0:?}")]
    UnknownServer(ServerId),

    /// The account doesn't exist or has no server in this role.
    #[error("account {0:?} has no {1:?} server")]
    NoServer(AccountId, ServerRole),
}
