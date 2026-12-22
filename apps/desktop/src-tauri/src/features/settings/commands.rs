use mrv_core::{CoreError, SettingKey, SettingScope};
use serde_json::Value;
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// One setting's JSON value, or `null` if it was never set. `scope` is `app`,
/// `account:<id>` or `identity:<id>`; `key` is dotted lowercase, such as `ui.tabs`.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)] // Tauri hands commands their arguments by value
pub async fn settings_get(
    core: State<'_, CoreState>,
    scope: String,
    key: String,
) -> Result<Option<Value>, CommandError> {
    let scope = parse_scope(scope)?;
    let key = SettingKey::parse(&key)?;
    Ok(core.0.settings().get(&scope, &key).await?)
}

/// Stores one setting. The core then emits `SettingChanged`.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)] // Tauri hands commands their arguments by value
pub async fn settings_set(
    core: State<'_, CoreState>,
    scope: String,
    key: String,
    value: Value,
) -> Result<(), CommandError> {
    let scope = parse_scope(scope)?;
    let key = SettingKey::parse(&key)?;
    Ok(core.0.settings().set(&scope, &key, &value).await?)
}

fn parse_scope(text: String) -> Result<SettingScope, CoreError> {
    SettingScope::from_db_key(&text).ok_or(CoreError::InvalidSettingScope(text))
}
