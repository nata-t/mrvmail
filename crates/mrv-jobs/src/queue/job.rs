use mrv_store::StoreError;
use mrv_types::JobId;
use rusqlite::{Connection, OptionalExtension, Row};

/// Where a job is in its life, stored as text in `jobs.state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Waiting for a worker, from `run_after` on.
    Queued,
    /// A worker has it.
    Running,
    Done,
    /// Failed [`super::MAX_ATTEMPTS`] times; it won't run again on its own.
    Failed,
}

impl JobState {
    #[must_use]
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    fn from_db_str(text: &str) -> Option<Self> {
        [Self::Queued, Self::Running, Self::Done, Self::Failed]
            .into_iter()
            .find(|state| state.as_db_str() == text)
    }
}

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
