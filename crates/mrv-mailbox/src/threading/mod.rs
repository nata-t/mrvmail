//! Threading: Thunderbird's preferences, then (4.5.2 onward) JWZ.

mod incremental;
mod jwz;
pub use incremental::{Incoming, Threaded, merge_threads, thread_message};
pub use jwz::{JwzMessage, JwzThread, Threading, thread_batch};
pub use rebuild::{RebuildReport, rebuild_threads};
pub use stats::refresh_threads;
mod prefs;
mod rebuild;
mod stats;

pub use prefs::ThreadingPrefs;
