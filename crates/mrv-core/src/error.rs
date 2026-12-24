use std::path::PathBuf;

use mrv_store::StoreError;

/// Errors from the core facade.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Store(#[from] StoreError),

    #[error(transparent)]
    Mailbox(#[from] mrv_mailbox::MailboxError),

    #[error(transparent)]
    Accounts(#[from] mrv_accounts::AccountsError),

    #[error(transparent)]
    Sync(#[from] mrv_sync::SyncError),

    #[error("could not create the data folder {path}: {source}")]
    DataDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("could not encode a job payload: {0}")]
    Payload(serde_json::Error),

    /// The HTTP client couldn't be set up.
    #[error("could not set up networking: {0}")]
    NetworkSetup(String),

    #[error("could not start logging: {0}")]
    Logging(String),

    #[error("`{0}` is not a valid setting scope")]
    InvalidSettingScope(String),

    #[error("`{0}` is not a valid setting key")]
    InvalidSettingKey(String),

    /// No attachment has this ID, or its part is gone from the message.
    #[error("no attachment {0}")]
    UnknownAttachment(i64),

    /// The attachment has no bytes; Thunderbird refuses to open or save it.
    #[error("the attachment {0} is empty")]
    EmptyAttachment(String),

    #[error("could not write {path}: {source}")]
    AttachmentFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("the value for setting `{key}` is {bytes} bytes, over the 256 KiB limit")]
    SettingTooLarge { key: String, bytes: usize },
}
