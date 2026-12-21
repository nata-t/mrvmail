use mrv_store::StoreError;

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
}
