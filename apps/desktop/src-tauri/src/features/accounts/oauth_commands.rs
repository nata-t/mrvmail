//! "Sign in with Google / Microsoft" in the Add Account flow: which button
//! to show, start the browser sign-in, cancel it. Progress comes as
//! `waitingForBrowser`, then `verifying` and `verified` or `failed`, or
//! `oAuthFailed`.

use mrv_accounts::AccountConfig;
use mrv_core::CoreError;
use mrv_types::{OAuthProvider, SetupId};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// The provider whose sign-in button the found config shows; `null` when it
/// doesn't use `OAuth2` or this build has no client for the provider.
#[tauri::command]
#[specta::specta]
pub async fn account_setup_oauth_provider(
    core: State<'_, CoreState>,
    setup_id: SetupId,
) -> Result<Option<OAuthProvider>, CommandError> {
    Ok(core
        .0
        .account_setup()
        .oauth_provider(setup_id)
        .map_err(CoreError::from)?)
}

/// Opens the provider's sign-in page in the browser and returns at once.
/// Calling it again ("Open the browser again") replaces the waiting one.
#[tauri::command]
#[specta::specta]
pub async fn account_setup_oauth_start(
    core: State<'_, CoreState>,
    setup_id: SetupId,
    edited: Option<AccountConfig>,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .account_setup()
        .setup_oauth_start(setup_id, edited)
        .await
        .map_err(CoreError::from)?)
}

/// Stops a waiting browser sign-in; its local port closes.
#[tauri::command]
#[specta::specta]
pub async fn account_setup_oauth_cancel(
    core: State<'_, CoreState>,
    setup_id: SetupId,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .account_setup()
        .setup_oauth_cancel(setup_id)
        .await
        .map_err(CoreError::from)?)
}
