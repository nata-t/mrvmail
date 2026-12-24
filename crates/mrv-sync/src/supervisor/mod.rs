//! One task per account that owns its connections and keeps its folders
//! current (02-architecture, "One `AccountSupervisor` per account").

mod account_supervisor;
mod backoff;
mod handle;

pub use account_supervisor::{AccountSupervisor, SupervisorConfig, SupervisorDeps};
pub use backoff::Backoff;
pub use handle::{StatusReport, SupervisorHandle, SyncCommand, SyncRequester};
/// The states a supervisor reports (`CoreEvent::AccountStatusChanged`).
pub use mrv_types::AccountStatus as SupervisorState;

#[cfg(test)]
#[path = "supervisor_tests.rs"]
mod tests;
