//! Workers that claim jobs and hand them to the handler for their kind.

mod cancel;
mod clock;
mod handler;
mod job_runner;
mod worker;

pub use cancel::RunningJobs;
pub use clock::{Clock, SystemClock};
pub use handler::{JobContext, JobFuture, JobHandler};
pub use job_runner::{JobRunner, RunnerConfig, default_workers};

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
