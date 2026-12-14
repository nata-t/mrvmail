use mrv_store::StoreError;
use rusqlite::Connection;

// ANCHOR: recover_running
/// At startup, nothing can be running yet: a job still marked running was
/// cut off when the app quit or crashed. It goes back to the queue, ready at
/// once, and its handler picks up where it can (an import skips what it
/// already committed). Returns how many jobs were recovered.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn recover_running(conn: &Connection, now: i64) -> Result<usize, StoreError> {
    let recovered = conn
        .prepare_cached("UPDATE jobs SET state = 'queued', run_after = ?1, updated_at = ?1 WHERE state = 'running'")?
        .execute([now])?;
    Ok(recovered)
}
// ANCHOR_END: recover_running
