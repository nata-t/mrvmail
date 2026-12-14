//! Progress and completion reports from running jobs.

mod events;
mod reporter;

pub use events::{JobEvents, JobRef, NoJobEvents};
pub use reporter::{DB_EVERY, EVENT_EVERY, ProgressReporter};

#[cfg(test)]
#[path = "reporter_tests.rs"]
mod tests;
