//! The sync engine as the webview sees it: whether a person is using the
//! app (9.8.3), every account's sync state and "Sync now" (9.9.2).
use mrv_types::{AccountId, AccountSyncStatus};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// Every running account's sync state, for the footer and the popover;
/// `SyncProgress` and `AccountStatusChanged` events keep it current.
// Tauri fixes the signature, and every command answers a `Result`.
#[allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
#[tauri::command]
#[specta::specta]
pub fn sync_status(core: State<'_, CoreState>) -> Result<Vec<AccountSyncStatus>, CommandError> {
    Ok(core.0.sync().status_all())
}

/// "Sync now" in the status popover: a full pass over the account.
#[tauri::command]
#[specta::specta]
pub async fn sync_now(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<(), CommandError> {
    core.0.sync().sync_now(account_id).await?;
    Ok(())
}

// ANCHOR: sync_now_all
/// "Check mail now" (F5, `key_getNewMessages`): every account polls at once.
/// It returns as soon as the requests are queued; the status shows the rest.
// Tauri fixes the signature, and every command answers a `Result`.
#[allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
#[tauri::command]
#[specta::specta]
pub fn sync_now_all(core: State<'_, CoreState>) -> Result<(), CommandError> {
    core.0.sync().sync_now_all();
    Ok(())
}
// ANCHOR_END: sync_now_all

// ANCHOR: sync_set_user_idle
/// The UI reports idleness (`kIdleTimeInSec` of no input) and the first
/// input after it. The prefetch job pauses while the user is active.
// Tauri fixes the signature, and every command answers a `Result`.
#[allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
#[tauri::command]
#[specta::specta]
pub fn sync_set_user_idle(core: State<'_, CoreState>, idle: bool) -> Result<(), CommandError> {
    core.0.set_user_idle(idle);
    Ok(())
}
// ANCHOR_END: sync_set_user_idle
