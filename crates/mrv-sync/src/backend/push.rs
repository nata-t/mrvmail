//! Push from the server (Phase 10.1): a backend that can wait for changes
//! (IMAP IDLE) says so; one that can't answers [`PushOutcome::Unsupported`]
//! and the account is polled instead.

// ANCHOR: push_outcome
/// How a wait for changes in one folder ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushOutcome {
    /// The server reported changes: in the watched folder, and in these
    /// other folders by server name (NOTIFY, 10.2.5). Sync them now.
    Changed {
        watched: bool,
        elsewhere: Vec<String>,
    },
    /// Nothing happened before the wait ran out.
    Timeout,
    /// This backend or server can't push; poll instead.
    Unsupported,
}
// ANCHOR_END: push_outcome
