/// Errors from opening, migrating or querying the database.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("database migration failed: {0}")]
    Migration(#[from] rusqlite_migration::Error),

    #[error("database file error: {0}")]
    Io(#[from] std::io::Error),

    /// SQLite keeps its old journal mode when WAL isn't possible, for example
    /// on some network file systems. We rely on WAL for concurrent readers.
    #[error("the database could not switch to WAL mode (it reported `{0}`)")]
    WalUnavailable(String),
}
