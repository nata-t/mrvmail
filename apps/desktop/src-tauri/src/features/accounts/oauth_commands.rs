//! "Sign in with Google / Microsoft" in the Add Account flow: which button
//! to show, start the browser sign-in, cancel it. Progress comes as
//! `waitingForBrowser`, then `verifying` and `verified` or `failed`, or
//! `oAuthFailed`. Also "Sign in again", "Test connection" and which accounts
//! need a new sign-in.

use mrv_accounts::AccountConfig;
use mrv_core::CoreError;
use mrv_net::TcpDialer;
use mrv_types::{AccountId, CancelToken, OAuthProvider, SetupId};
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

/// "Sign in again" for an account whose sign-in stopped working: the
/// browser sign-in, then the new grant is kept. Resolves when it's done.
#[tauri::command]
#[specta::specta]
pub async fn account_reauth(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .accounts()
        .reauth(account_id, &CancelToken::new())
        .await
        .map_err(CoreError::from)?)
}

/// "Test connection": signs in to both servers with what is stored.
#[tauri::command]
#[specta::specta]
pub async fn account_check_login(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .accounts()
        .check_login(account_id, &TcpDialer)
        .await
        .map_err(CoreError::from)?)
}

/// The accounts whose sign-in stopped working, for the sidebar's badge;
/// refetch on `AccountNeedsAuth` and `AccountsChanged`.
#[tauri::command]
#[specta::specta]
pub async fn accounts_needing_auth(
    core: State<'_, CoreState>,
) -> Result<Vec<AccountId>, CommandError> {
    Ok(core
        .0
        .accounts()
        .accounts_needing_auth()
        .await
        .map_err(CoreError::from)?)
}
