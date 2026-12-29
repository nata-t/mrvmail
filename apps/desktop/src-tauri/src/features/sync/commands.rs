//! What the webview tells the sync engine (9.8.3): whether a person is
//! using the app, so the body prefetch runs only while idle.
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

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
