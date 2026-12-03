use std::path::PathBuf;

use mrv_store::StoreError;

/// Errors from the core facade.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Store(#[from] StoreError),

    #[error("could not create the data folder {path}: {source}")]
    DataDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("could not start logging: {0}")]
    Logging(String),
}
