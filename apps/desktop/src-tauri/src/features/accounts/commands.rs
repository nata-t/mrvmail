//! Accounts: the list, and the Add Account flow (`views/email.mjs`): start
//! a setup, read what the lookup found, re-test typed settings, verify with the password, trust a
//! certificate, save. The webview follows each setup through
//! `AccountSetupProgress` events.

use mrv_accounts::{AccountConfig, AccountsError, Secret};
use mrv_core::CoreError;
use mrv_net::Fingerprint;
use mrv_types::{AccountId, AccountSummary, SetupId};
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

/// Starts a setup for `email` and returns at once; the lookup runs in the
/// background, reported as `lookingUp`, `guessing`, then `found` or
/// `notFound`.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub async fn account_setup_start(
    core: State<'_, CoreState>,
    email: String,
    real_name: String,
) -> Result<SetupId, CommandError> {
    Ok(core
        .0
        .account_setup()
        .start_setup(&email, &real_name)
        .map_err(CoreError::from)?)
}

/// Stops a setup and forgets it; a running lookup ends quietly.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn account_setup_cancel(
    core: State<'_, CoreState>,
    setup_id: SetupId,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .account_setup()
        .cancel_setup(setup_id)
        .map_err(CoreError::from)?)
}

/// The config found, guessed or last edited; `null` when the lookup found
/// nothing (or hasn't ended yet).
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn account_setup_config(
    core: State<'_, CoreState>,
    setup_id: SetupId,
) -> Result<Option<AccountConfig>, CommandError> {
    Ok(core
        .0
        .account_setup()
        .config(setup_id)
        .map_err(CoreError::from)?)
}

/// "Re-test" on the manual form: guesses again from `partial`, where a set
/// host is the only host tried and port 0 means "detect"; stages follow as
/// for `account_setup_start`, ending in `found` or `notFound`.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn account_setup_retest(
    core: State<'_, CoreState>,
    setup_id: SetupId,
    partial: AccountConfig,
) -> Result<(), CommandError> {
    Ok(core
        .0
        .account_setup()
        .retest_setup(setup_id, partial)
        .map_err(CoreError::from)?)
}

// ANCHOR: account_setup_verify
/// Signs in to both servers with `password`, using `edited` when the user
/// changed the config, and resolves to the config as it signed in. A
/// failure is reported as a `failed` stage too. The password is wrapped in
/// a `Secret` before anything else touches it, and never logged.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub async fn account_setup_verify(
    core: State<'_, CoreState>,
    setup_id: SetupId,
    edited: Option<AccountConfig>,
    password: String,
) -> Result<AccountConfig, CommandError> {
    let secret = Secret::new(password);
    Ok(core
        .0
        .account_setup()
        .verify_setup(setup_id, edited, secret)
        .await
        .map_err(CoreError::from)?)
}
// ANCHOR_END: account_setup_verify

/// Trusts the certificate the last verification was refused for, named by
/// its colon-hex SHA-256 fingerprint; verify again afterwards.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn account_setup_trust_certificate(
    core: State<'_, CoreState>,
    setup_id: SetupId,
    sha256: String,
) -> Result<(), CommandError> {
    let fingerprint: Fingerprint = sha256
        .parse()
        .map_err(|_| CoreError::from(AccountsError::UntrustableCertificate))?;
    Ok(core
        .0
        .account_setup()
        .trust_certificate(setup_id, fingerprint)
        .map_err(CoreError::from)?)
}

/// Saves the verified account (password in the keychain) and ends the
/// setup; the core then emits `AccountsChanged`.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub async fn account_setup_finish(
    core: State<'_, CoreState>,
    setup_id: SetupId,
) -> Result<AccountId, CommandError> {
    Ok(core
        .0
        .account_setup()
        .finish_setup(setup_id)
        .await
        .map_err(CoreError::from)?)
}
