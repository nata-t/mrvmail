//! Threading: Thunderbird's preferences, then (4.5.2 onward) JWZ.

mod incremental;
mod jwz;
pub use incremental::{Incoming, Threaded, merge_threads, thread_message};
pub use jwz::{JwzMessage, JwzThread, Threading, thread_batch};
mod prefs;

pub use prefs::ThreadingPrefs;
