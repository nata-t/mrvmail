use mrv_store::StoreError;

/// Errors from mailbox operations.
#[derive(Debug, thiserror::Error)]
pub enum MailboxError {
    #[error(transparent)]
    Store(#[from] StoreError),

    /// A view that can't be shown, such as one over no folders.
    #[error("invalid view: {0}")]
    InvalidView(String),
}
