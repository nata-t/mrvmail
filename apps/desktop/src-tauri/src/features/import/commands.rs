use mrv_types::{ImportSource, JobId};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// Queues an import into Local Folders and returns its job. The webview hears
/// `JobProgress` (in bytes) and `JobFinished` for it.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub async fn start_import(
    core: State<'_, CoreState>,
    source: ImportSource,
) -> Result<JobId, CommandError> {
    Ok(core.0.start_import(&source).await?)
}
