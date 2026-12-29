//! Keeping folders current without being asked (Phase 10): the IDLE loop
//! on the Inbox; polling and NOTIFY for the other folders join it in 10.2.
mod idle_cycle;
mod idle_loop;
mod idle_timing;
mod notify_hints;
mod poll_pass;
mod poll_settings;
mod poll_targets;
mod status_probe;

pub use idle_loop::{FolderSyncer, IdleLoopCtx, IdleLoopEnd, run_idle_loop};
pub use idle_timing::IdleTiming;
pub(crate) use notify_hints::ends_wait;
pub use notify_hints::{NotifyHints, notify_hints};
pub use poll_pass::poll_account;
pub use poll_settings::PollSettings;
pub use poll_targets::{PollTargetInput, PollTick, folders_to_probe};
pub use status_probe::status_changed;
