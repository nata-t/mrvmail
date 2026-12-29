use serde::{Deserialize, Serialize};

// ANCHOR: connection_state
/// How an account is kept current right now (Phase 10), as the sync status
/// says it: "Live", "Checking every 10 min", "Reconnecting in 32 s".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConnectionState {
    /// Opening the first connection.
    Connecting,
    /// A connection waits in IDLE: new mail shows up as it arrives.
    Idle,
    /// No push from this server: folders are checked on a timer.
    Polling,
    /// The network is down; nothing is tried until it is back.
    Offline,
    /// The connection was lost; the next try is at `retry_at` (Unix
    /// seconds).
    Reconnecting { retry_at: i64 },
    /// The login was refused: a new password or grant is needed.
    NeedsAuth,
    /// The server can't be used as set up, such as a refused certificate;
    /// no retries until the user changes something.
    Failed,
}
// ANCHOR_END: connection_state
