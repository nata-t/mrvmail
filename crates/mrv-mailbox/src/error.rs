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

    /// No message has this ID.
    #[error("no message {0:?}")]
    UnknownMessage(mrv_types::MessageId),

    /// No message belongs to this thread.
    #[error("no thread {0:?}")]
    UnknownThread(mrv_types::ThreadId),

    /// Remote content can't be allowed for this message's sender: it has no
    /// usable address, or its domain is a public suffix.
    #[error("no sender to allow remote content for in message {0:?}")]
    NoRemoteSender(mrv_types::MessageId),

    /// A background task panicked or was cancelled before it finished.
    #[error("background task failed: {0}")]
    Task(String),
}
