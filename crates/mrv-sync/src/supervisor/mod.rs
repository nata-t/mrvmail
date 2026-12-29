//! One task per account that owns its connections and keeps its folders
//! current (02-architecture, "One `AccountSupervisor` per account").

mod account_supervisor;
mod backoff;
mod connection_state;
mod cycle;
mod handle;
mod passes;
mod poll_clock;
mod progress_throttle;
mod push_syncer;
mod push_task;
mod retry_class;
mod sync_loop;
mod transitions;

pub use account_supervisor::{AccountSupervisor, SupervisorConfig, SupervisorDeps};
pub use backoff::Backoff;
pub use connection_state::{SupervisorEffect, SupervisorInput, next_state};
pub use handle::{StatusReport, SupervisorHandle, SyncCommand, SyncRequester};
/// The states a supervisor reports (`CoreEvent::AccountStatusChanged`).
pub use mrv_types::AccountStatus as SupervisorState;
pub use progress_throttle::{PROGRESS_EVERY, ThrottledEvents};
pub use retry_class::{RetryClass, classify, classify_sync};
pub use sync_loop::{AccountSyncReport, SyncPass, sync_account, sync_one};
pub(crate) use sync_loop::{sync_folders, synced_folders};

#[cfg(test)]
#[path = "supervisor_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sync_loop_tests.rs"]
mod sync_loop_tests;
