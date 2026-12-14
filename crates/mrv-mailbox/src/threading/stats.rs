use std::collections::BTreeSet;

use mrv_store::{StoreError, update_thread_stats};
use mrv_types::ThreadId;
use rusqlite::Connection;

// ANCHOR: refresh_threads
/// Recomputes every thread a batch touched, once each, after the batch's
/// messages are threaded. Threads merged away no longer exist and are skipped.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if an update fails.
pub fn refresh_threads(conn: &Connection, touched: &BTreeSet<ThreadId>) -> Result<(), StoreError> {
    for &thread in touched {
        update_thread_stats(conn, thread)?;
    }
    Ok(())
}
// ANCHOR_END: refresh_threads

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
