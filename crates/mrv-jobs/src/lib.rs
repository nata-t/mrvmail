//! The durable job queue: long work (imports now; indexing, prefetch and
//! embeddings later) is a row in `jobs`, so it survives restarts and reports
//! progress (02-architecture, "Every long task is a job").
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod progress;
mod queue;

mod runner;

pub use progress::{DB_EVERY, EVENT_EVERY, JobEvents, JobRef, NoJobEvents, ProgressReporter};
pub use queue::{
    CANCELLED, JobRow, JobState, MAX_ATTEMPTS, NewJob, cancel_job, claim_next, complete, enqueue,
    fail, find_job, list_jobs, mark_cancelled, recover_running, retry_delay,
};
pub use runner::{
    Clock, JobContext, JobFuture, JobHandler, JobRunner, RunnerConfig, RunningJobs, SystemClock,
    default_workers,
};
