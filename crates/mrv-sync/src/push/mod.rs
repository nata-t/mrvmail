//! Keeping folders current without being asked (Phase 10): the IDLE loop
//! on the Inbox; polling and NOTIFY for the other folders join it in 10.2.
mod idle_cycle;
mod idle_loop;
mod idle_timing;

pub use idle_loop::{FolderSyncer, IdleLoopCtx, IdleLoopEnd, run_idle_loop};
pub use idle_timing::IdleTiming;
