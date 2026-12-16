use mrv_store::StoreError;

/// Errors from mailbox operations.
#[derive(Debug, thiserror::Error)]
pub enum MailboxError {
    #[error(transparent)]
    Store(#[from] StoreError),

    /// A view that can't be shown, such as one over no folders.
    #[error("invalid view: {0}")]
    InvalidView(String),

    /// No open view has this handle; it was closed, or evicted as the least
    /// recently used.
    #[error("no open view {0}")]
    UnknownView(u32),

    /// A batch's blobs couldn't be made durable, so none of its messages may
    /// be committed. Carries the cause.
    #[error("message bytes couldn't be saved: {0}")]
    BlobsNotSaved(String),
}
