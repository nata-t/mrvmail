use mrv_core::CoreError;
use mrv_types::AccountSummary;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// Every account, Local Folders included, in sidebar order. The list
/// changes when the core emits `AccountsChanged`.
#[tauri::command]
#[specta::specta]
pub async fn accounts_list(
    core: State<'_, CoreState>,
) -> Result<Vec<AccountSummary>, CommandError> {
    Ok(core
        .0
        .accounts()
        .list_accounts()
        .await
        .map_err(CoreError::from)?)
}
