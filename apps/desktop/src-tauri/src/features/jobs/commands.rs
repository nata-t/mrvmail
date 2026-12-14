use mrv_types::{JobId, JobSummary};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// Cancels a queued or running job; returns whether there was anything to
/// cancel. A cancelled import keeps the messages it already stored.
#[tauri::command]
#[specta::specta]
pub async fn cancel_job(core: State<'_, CoreState>, id: JobId) -> Result<bool, CommandError> {
    Ok(core.0.cancel_job(id).await?)
}

/// Every job, newest first, or only the queued and running ones.
#[tauri::command]
#[specta::specta]
pub async fn list_jobs(
    core: State<'_, CoreState>,
    active_only: bool,
) -> Result<Vec<JobSummary>, CommandError> {
    Ok(core.0.list_jobs(active_only).await?)
}
