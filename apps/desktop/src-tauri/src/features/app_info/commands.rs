use mrv_core::CoreInfo;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

// ANCHOR: core_info_command
/// Version, data folder, schema version and database size for the status card.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)] // Tauri hands commands their `State` by value
pub async fn core_info(core: State<'_, CoreState>) -> Result<CoreInfo, CommandError> {
    Ok(core.0.info().await?)
}
// ANCHOR_END: core_info_command
