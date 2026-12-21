/// Errors from account operations.
#[derive(Debug, thiserror::Error)]
pub enum AccountsError {
    /// An email address without exactly one `@`, or with an empty side.
    #[error("not an email address: {0:?}")]
    InvalidAddress(String),

    /// The sender name is empty (`replaceVariables` requires one).
    #[error("the name is empty")]
    EmptyName,
}
