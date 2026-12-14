use mrv_store::StoreError;
use mrv_types::JobId;
use rusqlite::{Connection, params};

use mrv_types::JobState;

/// A job to add.
#[derive(Debug, Clone)]
pub struct NewJob<'a> {
    pub kind: &'a str,
    /// The handler's input, already serialized as JSON.
    pub payload: &'a str,
    /// Lower runs first; 100 is the default.
    pub priority: i64,
    /// Unix seconds; `now` to run as soon as a worker is free.
    pub run_after: i64,
}

/// Adds a queued job and returns its ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn enqueue(conn: &Connection, job: &NewJob<'_>, now: i64) -> Result<JobId, StoreError> {
    conn.prepare_cached(
        "INSERT INTO jobs (kind, payload, priority, state, run_after, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
    )?
    .execute(params![
        job.kind,
        job.payload,
        job.priority,
        JobState::Queued.as_db_str(),
        job.run_after,
        now
    ])?;
    Ok(JobId(conn.last_insert_rowid()))
}
