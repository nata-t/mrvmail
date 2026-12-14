//! Queue operations on the `jobs` table. Each takes a connection, so callers
//! run them inside the writer's transaction.

mod claim;
mod enqueue;
mod finish;
mod job;
mod recover;

pub use claim::claim_next;
pub use enqueue::{NewJob, enqueue};
pub use finish::{CANCELLED, MAX_ATTEMPTS, complete, fail, mark_cancelled, retry_delay};
pub use job::{JobRow, JobState, find_job};
pub use recover::recover_running;

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
