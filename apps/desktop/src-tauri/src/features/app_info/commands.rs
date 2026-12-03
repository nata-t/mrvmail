use mrv_core::CoreInfo;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

// ANCHOR: core_info_command
/// Version, data folder, schema version and database size for the status card.
#[tauri::command]
#[specta::specta]
pub fn core_info(core: State<'_, CoreState>) -> Result<CoreInfo, CommandError> {
    Ok(core.0.info()?)
}
// ANCHOR_END: core_info_command
