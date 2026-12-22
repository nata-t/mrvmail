//! Account settings (`am-server.xhtml`, `am-identity-edit.xhtml`,
//! `SmtpServerEdit.xhtml`, `am-copies.inc.xhtml`) and removal
//! (`removeAccount.js`), and the account name (`am-main.xhtml`). Every change emits `AccountsChanged`.

use mrv_accounts::{
    AccountDetails, AccountSettingKey, IdentityPatch, IdentitySettingKey, RemoveOptions, Secret,
    ServerPatch,
};
use mrv_core::CoreError;
use mrv_net::TcpDialer;
use mrv_types::{AccountId, IdentityId, ServerId};
use serde_json::Value;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// One account's servers, identities and settings, defaults filled in.
#[tauri::command]
#[specta::specta]
pub async fn account_details(
    core: State<'_, CoreState>,
    account_id: AccountId,
) -> Result<AccountDetails, CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .account_details(account_id)
        .await
        .map_err(CoreError::from)?)
}

// ANCHOR: account_update_server
/// Saves a server's fields; a changed login is signed in to first with the
/// saved password, and a failure keeps the old values.
#[tauri::command]
#[specta::specta]
pub async fn account_update_server(
    core: State<'_, CoreState>,
    patch: ServerPatch,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .update_server(TcpDialer, patch)
        .await
        .map_err(CoreError::from)?)
}
// ANCHOR_END: account_update_server

/// Saves an identity's name, address, Reply-To and organization.
#[tauri::command]
#[specta::specta]
pub async fn account_update_identity(
    core: State<'_, CoreState>,
    patch: IdentityPatch,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .update_identity(patch)
        .await
        .map_err(CoreError::from)?)
}

/// Saves one account setting, checked against its typed key.
#[tauri::command]
#[specta::specta]
pub async fn account_setting_set(
    core: State<'_, CoreState>,
    account_id: AccountId,
    key: AccountSettingKey,
    value: Value,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .set_account_setting(account_id, key, value)
        .await
        .map_err(CoreError::from)?)
}

/// Saves one identity setting, checked against its typed key.
#[tauri::command]
#[specta::specta]
pub async fn identity_setting_set(
    core: State<'_, CoreState>,
    identity_id: IdentityId,
    key: IdentitySettingKey,
    value: Value,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .set_identity_setting(identity_id, key, value)
        .await
        .map_err(CoreError::from)?)
}

/// "Change password": the new password goes straight into a `Secret` and
/// the keychain; it is never logged or stored in the database.
#[tauri::command]
#[specta::specta]
pub async fn account_set_password(
    core: State<'_, CoreState>,
    server_id: ServerId,
    password: String,
) -> Result<(), CommandError> {
    let secret = Secret::new(password);
    let accounts = core.0.accounts();
    Ok(accounts
        .set_password(server_id, secret)
        .await
        .map_err(CoreError::from)?)
}

/// Removes an account, and its saved passwords no other server uses when
/// `options.remove_credentials` is set.
#[tauri::command]
#[specta::specta]
pub async fn account_remove(
    core: State<'_, CoreState>,
    account_id: AccountId,
    options: RemoveOptions,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .remove_account(account_id, options)
        .await
        .map_err(CoreError::from)?)
}

/// Renames an account; an empty name goes back to its address.
#[tauri::command]
#[specta::specta]
pub async fn account_rename(
    core: State<'_, CoreState>,
    account_id: AccountId,
    name: String,
) -> Result<(), CommandError> {
    let accounts = core.0.accounts();
    Ok(accounts
        .rename_account(account_id, &name)
        .await
        .map_err(CoreError::from)?)
}
