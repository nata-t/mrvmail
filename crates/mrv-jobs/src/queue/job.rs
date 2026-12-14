use mrv_store::StoreError;
use mrv_types::{JobId, JobState, JobSummary};
use rusqlite::{Connection, OptionalExtension, Row};

/// One row of `jobs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRow {
    pub id: JobId,
    /// Which handler runs it, such as `import_mailbox`.
    pub kind: String,
    /// The handler's input, as JSON.
    pub payload: String,
    /// Lower runs first.
    pub priority: i64,
    pub state: JobState,
    /// Failures so far.
    pub attempts: u32,
    /// Unix seconds before which it won't be claimed.
    pub run_after: i64,
    pub progress_done: Option<i64>,
    pub progress_total: Option<i64>,
    pub last_error: Option<String>,
}

/// The columns [`job_from_row`] reads, in order.
pub(crate) const JOB_COLUMNS: &str = "id, kind, payload, priority, state, attempts, run_after, progress_done, progress_total, last_error";

pub(crate) fn job_from_row(row: &Row<'_>) -> rusqlite::Result<JobRow> {
    let state: String = row.get(4)?;
    Ok(JobRow {
        id: JobId(row.get(0)?),
        kind: row.get(1)?,
        payload: row.get(2)?,
        priority: row.get(3)?,
        state: JobState::from_db_str(&state).unwrap_or(JobState::Failed),
        attempts: row.get(5)?,
        run_after: row.get(6)?,
        progress_done: row.get(7)?,
        progress_total: row.get(8)?,
        last_error: row.get(9)?,
    })
}

/// One job by ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn find_job(conn: &Connection, id: JobId) -> Result<Option<JobRow>, StoreError> {
    let sql = format!("SELECT {JOB_COLUMNS} FROM jobs WHERE id = ?1");
    Ok(conn
        .prepare_cached(&sql)?
        .query_row([id.0], job_from_row)
        .optional()?)
}

/// Every job, newest first; with `active_only`, just the queued and running ones.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn list_jobs(conn: &Connection, active_only: bool) -> Result<Vec<JobRow>, StoreError> {
    let sql = format!(
        "SELECT {JOB_COLUMNS} FROM jobs \
         WHERE NOT ?1 OR state IN ('queued', 'running') ORDER BY id DESC"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map([active_only], job_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

impl JobRow {
    /// What the UI shows of this job.
    #[must_use]
    pub fn summary(&self) -> JobSummary {
        let count = |n: Option<i64>| n.and_then(|n| u64::try_from(n).ok());
        JobSummary {
            id: self.id,
            kind: self.kind.clone(),
            state: self.state,
            progress_done: count(self.progress_done),
            progress_total: count(self.progress_total),
            last_error: self.last_error.clone(),
        }
    }
}
