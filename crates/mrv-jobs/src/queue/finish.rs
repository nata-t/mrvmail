use mrv_store::StoreError;
use mrv_types::JobId;
use rusqlite::{Connection, OptionalExtension, params};

use mrv_types::JobState;

/// Failures before a job stays failed.
pub const MAX_ATTEMPTS: u32 = 5;

/// How long to wait after the `attempts`-th failure: 2, 4, 8, 16 seconds.
#[must_use]
pub fn retry_delay(attempts: u32) -> i64 {
    1_i64 << attempts.min(30)
}

/// Marks a job done.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn complete(conn: &Connection, id: JobId, now: i64) -> Result<(), StoreError> {
    conn.prepare_cached(
        "UPDATE jobs SET state = 'done', last_error = NULL, updated_at = ?2 WHERE id = ?1",
    )?
    .execute(params![id.0, now])?;
    Ok(())
}

// ANCHOR: fail
/// Records a failure. Until the job has failed [`MAX_ATTEMPTS`] times it goes
/// back to the queue after [`retry_delay`] (2, 4, 8, 16 seconds); then it
/// stays failed. Returns the state it ends in.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn fail(conn: &Connection, id: JobId, error: &str, now: i64) -> Result<JobState, StoreError> {
    let attempts: u32 = conn
        .prepare_cached("SELECT attempts + 1 FROM jobs WHERE id = ?1")?
        .query_row([id.0], |r| r.get(0))?;
    let state = if attempts >= MAX_ATTEMPTS {
        JobState::Failed
    } else {
        JobState::Queued
    };
    conn.prepare_cached(
        "UPDATE jobs SET state = ?2, attempts = ?3, last_error = ?4, run_after = ?5, updated_at = ?6
         WHERE id = ?1",
    )?
    .execute(params![id.0, state.as_db_str(), attempts, error, now + retry_delay(attempts), now])?;
    Ok(state)
}
// ANCHOR_END: fail

/// The `last_error` a cancelled job keeps.
pub const CANCELLED: &str = "cancelled";

// ANCHOR: mark_cancelled
/// Stops a job for good: a running job its worker gave up on, or a queued
/// one that hasn't started. It is kept as failed with the error "cancelled",
/// so it never retries. Returns whether the job was queued or running.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn mark_cancelled(conn: &Connection, id: JobId, now: i64) -> Result<bool, StoreError> {
    let changed = conn
        .prepare_cached(
            "UPDATE jobs SET state = 'failed', last_error = ?2, updated_at = ?3
             WHERE id = ?1 AND state IN ('queued', 'running')",
        )?
        .execute(params![id.0, CANCELLED, now])?;
    Ok(changed > 0)
}
// ANCHOR_END: mark_cancelled

/// Cancels a job and says what state it was in: `Some(Queued)` or
/// `Some(Running)` if it was cancelled, `None` if it had already ended. A
/// running job also needs its worker told (`RunningJobs::cancel_claimed`).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the job can't be read or updated.
pub fn cancel_job(conn: &Connection, id: JobId, now: i64) -> Result<Option<JobState>, StoreError> {
    let state: Option<String> = conn
        .prepare_cached("SELECT state FROM jobs WHERE id = ?1")?
        .query_row([id.0], |r| r.get(0))
        .optional()?;
    let before = state.as_deref().and_then(JobState::from_db_str);
    let active = matches!(before, Some(JobState::Queued | JobState::Running));
    Ok(if active && mark_cancelled(conn, id, now)? {
        before
    } else {
        None
    })
}
