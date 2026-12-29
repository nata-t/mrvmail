use serde::{Deserialize, Serialize};

/// What an account's supervisor is doing (8.6.5), as the sidebar's status
/// dot shows it. The full sync status comes in Phase 9.9.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    /// Opening the first connection, or trying again after a failure.
    #[default]
    Connecting,
    /// The last refresh worked.
    Online,
    /// The server can't be reached; the supervisor retries with backoff.
    Offline,
    /// The login was refused: a new password or grant is needed.
    NeedsAuth,
}
