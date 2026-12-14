//! The import driver: plan the folders, read and prepare messages on a
//! blocking thread, commit them as they come.

mod driver;
mod plan;
mod producer;
mod progress;
mod source;

pub use driver::import;
pub use progress::{ImportProgress, ImportReport, NoProgress, ProgressSink};
pub use source::ImportSource;
