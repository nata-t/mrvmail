//! Threading: Thunderbird's preferences, then (4.5.2 onward) JWZ.

mod jwz;
pub use jwz::{JwzMessage, JwzThread, Threading, thread_batch};
mod prefs;

pub use prefs::ThreadingPrefs;
