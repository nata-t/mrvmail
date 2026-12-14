/// Errors from reading a mailbox.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// The file doesn't start with a `From ` line, so it isn't an mbox
    /// (Thunderbird's `NS_MSG_ERROR_MBOX_MALFORMED`).
    #[error("not an mbox file: it doesn't start with a \"From \" line")]
    MboxMalformed,

    #[error("could not read the mailbox: {0}")]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Mailbox(#[from] mrv_mailbox::MailboxError),

    /// The background reader stopped unexpectedly (it panicked).
    #[error("the import's reader stopped unexpectedly")]
    ReaderStopped,
}
