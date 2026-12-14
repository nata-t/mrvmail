use serde::{Deserialize, Serialize};

use crate::JobId;

/// Where a job is in its life, stored as text in `jobs.state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum JobState {
    /// Waiting for a worker, from `run_after` on.
    Queued,
    /// A worker has it.
    Running,
    Done,
    /// Failed five times, or cancelled; it won't run again on its own.
    Failed,
}

impl JobState {
    const ALL: [Self; 4] = [Self::Queued, Self::Running, Self::Done, Self::Failed];

    #[must_use]
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    #[must_use]
    pub fn from_db_str(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|state| state.as_db_str() == text)
    }
}

/// A job as the UI lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct JobSummary {
    pub id: JobId,
    /// Which handler runs it, such as `import_mailbox`.
    pub kind: String,
    pub state: JobState,
    /// Units done and in total, in whatever the job counts (bytes for imports).
    pub progress_done: Option<u64>,
    pub progress_total: Option<u64>,
    /// Why the last run failed; `cancelled` for a cancelled job.
    pub last_error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_round_trip_through_their_column_text() {
        for state in JobState::ALL {
            assert_eq!(JobState::from_db_str(state.as_db_str()), Some(state));
        }
        assert_eq!(JobState::from_db_str("paused"), None);
    }
}
