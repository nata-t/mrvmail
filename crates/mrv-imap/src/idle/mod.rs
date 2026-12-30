//! IDLE (RFC 2177, Phase 10.1): the connection waits in the selected
//! mailbox and the server reports changes as they happen.
//! [`IdleSession::start`] enters it, [`IdleSession::next_event`] reads what
//! the server says, and [`IdleSession::done`] leaves it.
mod idle_done;
mod idle_event;
mod idle_session;

pub use idle_done::DoneMode;
pub use idle_event::IdleEvent;
pub(crate) use idle_event::from_data;
pub use idle_session::IdleSession;

#[cfg(test)]
#[path = "idle_tests.rs"]
mod tests;
