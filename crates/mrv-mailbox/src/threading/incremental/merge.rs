use mrv_store::{StoreError, delete_thread};
use mrv_types::ThreadId;
use rusqlite::{Connection, params};

// ANCHOR: merge_threads
/// Moves every message of `absorb` into `keep` and deletes `absorb`. Used
/// when a new message turns out to connect two threads.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update or delete fails.
pub fn merge_threads(
    conn: &Connection,
    keep: ThreadId,
    absorb: ThreadId,
) -> Result<(), StoreError> {
    if keep == absorb {
        return Ok(());
    }
    conn.prepare_cached("UPDATE messages SET thread_id = ?1 WHERE thread_id = ?2")?
        .execute(params![keep.0, absorb.0])?;
    delete_thread(conn, absorb)?;
    Ok(())
}
// ANCHOR_END: merge_threads
