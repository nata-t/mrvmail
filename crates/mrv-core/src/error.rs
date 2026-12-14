use std::path::PathBuf;

use mrv_store::StoreError;

/// Errors from the core facade.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Store(#[from] StoreError),

    #[error(transparent)]
    Mailbox(#[from] mrv_mailbox::MailboxError),

    #[error("could not create the data folder {path}: {source}")]
    DataDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("could not encode a job payload: {0}")]
    Payload(serde_json::Error),

    #[error("could not start logging: {0}")]
    Logging(String),

    #[error("`{0}` is not a valid setting scope")]
    InvalidSettingScope(String),

    #[error("`{0}` is not a valid setting key")]
    InvalidSettingKey(String),

    #[error("the value for setting `{key}` is {bytes} bytes, over the 256 KiB limit")]
    SettingTooLarge { key: String, bytes: usize },
}
