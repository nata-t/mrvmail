//! The supervisor's connection states and how they change (10.3.5), as a
//! pure function so every transition is table-tested.
use mrv_types::ConnectionState;

use super::retry_class::RetryClass;

/// What happened to the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupervisorInput {
    /// A pass worked; `push` says whether the IDLE loop runs.
    PassSucceeded {
        push: bool,
    },
    /// A pass failed; a transient failure retries at `retry_at` (Unix s).
    PassFailed {
        class: RetryClass,
        retry_at: i64,
    },
    /// The IDLE connection died, such as a `DONE` with no answer in 30 s.
    IdleLost,
    NetworkLost,
    NetworkBack,
}

/// What the supervisor does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupervisorEffect {
    /// Run a full pass now.
    ConnectNow,
    /// Wait until this time (Unix s), then run a full pass.
    RetryAt(i64),
    ResetBackoff,
    /// Stop the IDLE loop; its connection is likely dead.
    StopPush,
    /// No attempts until a command from the user.
    WaitForUser,
    /// No attempts at all until the network is back.
    WaitForNetwork,
}

use SupervisorEffect as E;

// ANCHOR: next_state
/// The state after `input`, and what to do. Offline means no attempts at
/// all: results that arrive late are ignored until the network is back,
/// which resets the backoff and connects at once.
#[must_use]
pub fn next_state(
    state: ConnectionState,
    input: SupervisorInput,
) -> (ConnectionState, Vec<SupervisorEffect>) {
    use ConnectionState as S;
    use SupervisorInput as I;
    match (state, input) {
        (_, I::NetworkLost) => (S::Offline, vec![E::StopPush, E::WaitForNetwork]),
        (S::Offline, I::NetworkBack) => (S::Connecting, vec![E::ResetBackoff, E::ConnectNow]),
        (S::Offline, _) => (S::Offline, vec![E::WaitForNetwork]),
        (state, I::NetworkBack) => (state, vec![]),
        (_, I::PassSucceeded { push: true }) => (S::Idle, vec![E::ResetBackoff]),
        (_, I::PassSucceeded { push: false }) => (S::Polling, vec![E::ResetBackoff]),
        (_, I::IdleLost) => (S::Connecting, vec![E::StopPush, E::ConnectNow]),
        (_, I::PassFailed { class, retry_at }) => failed(class, retry_at),
    }
}
// ANCHOR_END: next_state

fn failed(class: RetryClass, retry_at: i64) -> (ConnectionState, Vec<SupervisorEffect>) {
    match class {
        RetryClass::Transient => (
            ConnectionState::Reconnecting { retry_at },
            vec![E::RetryAt(retry_at)],
        ),
        RetryClass::NeedsAuth => (
            ConnectionState::NeedsAuth,
            vec![E::StopPush, E::WaitForUser],
        ),
        RetryClass::Fatal => (ConnectionState::Failed, vec![E::StopPush, E::WaitForUser]),
    }
}

#[cfg(test)]
#[path = "connection_state_tests.rs"]
mod tests;
