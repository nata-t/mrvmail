use mrv_store::StoreError;
use rusqlite::{Connection, OptionalExtension};

use super::JobRow;
use super::job::{JOB_COLUMNS, job_from_row};

// ANCHOR: claim_next
/// Takes the next job that may run at `now` and marks it running, in one
/// `UPDATE … RETURNING`, so two workers can never take the same job. The
/// lowest priority number goes first, then the earliest `run_after`, then the
/// oldest; the `jobs_claim` index serves that order.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn claim_next(conn: &Connection, now: i64) -> Result<Option<JobRow>, StoreError> {
    let sql = format!(
        "UPDATE jobs SET state = 'running', updated_at = ?1
         WHERE id = (SELECT id FROM jobs WHERE state = 'queued' AND run_after <= ?1
                     ORDER BY priority, run_after, id LIMIT 1)
         RETURNING {JOB_COLUMNS}"
    );
    Ok(conn
        .prepare_cached(&sql)?
        .query_row([now], job_from_row)
        .optional()?)
}
// ANCHOR_END: claim_next
