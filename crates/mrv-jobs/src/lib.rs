//! The durable job queue: long work (imports now; indexing, prefetch and
//! embeddings later) is a row in `jobs`, so it survives restarts and reports
//! progress (02-architecture, "Every long task is a job").
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod queue;

pub use queue::{
    JobRow, JobState, MAX_ATTEMPTS, NewJob, claim_next, complete, enqueue, fail, find_job,
    recover_running, retry_delay,
};
