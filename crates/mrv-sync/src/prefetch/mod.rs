//! Downloading bodies in the background while the app is idle
//! (`nsAutoSyncManager`, `nsAutoSyncState`): which messages first, how
//! they are grouped, and the durable job that runs it.
mod activity;
mod groups;
mod prefetch_job;
mod strategy;

pub use activity::{IDLE_AFTER, UserActivity};
pub use groups::{DEFAULT_GROUP_BYTES, GROUP_RETRY_COUNT, Group, Queue, next_group};
pub use prefetch_job::{PREFETCH_JOB, PrefetchJob};
pub use strategy::{
    Candidate, FIRST_PASS_SIZE, PrefetchSettings, folder_rank, is_excluded, sort_candidates,
};

#[cfg(test)]
#[path = "prefetch_job_tests.rs"]
mod prefetch_job_tests;
