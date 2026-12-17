use mrv_core::CoreError;
use mrv_types::{MessageDetail, MessageId, RemotePermissionView, RemoteScope};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

/// One message's header fields, body choice, attachments and part outline.
/// The body itself loads in the message frame through `mrv://`.
#[tauri::command]
#[specta::specta]
pub async fn get_message(
    core: State<'_, CoreState>,
    id: MessageId,
) -> Result<MessageDetail, CommandError> {
    Ok(core
        .0
        .mailbox()
        .message_detail(id)
        .await
        .map_err(CoreError::from)?)
}

/// Lets a message load remote content once, or always for its sender or domain.
#[tauri::command]
#[specta::specta]
pub async fn allow_remote_content(
    core: State<'_, CoreState>,
    id: MessageId,
    scope: RemoteScope,
) -> Result<(), CommandError> {
    Ok(core.0.allow_remote_content(id, scope).await?)
}

/// Every stored sender and domain permission (Settings → Privacy).
#[tauri::command]
#[specta::specta]
pub async fn list_remote_permissions(
    core: State<'_, CoreState>,
) -> Result<Vec<RemotePermissionView>, CommandError> {
    Ok(core.0.list_remote_permissions().await?)
}

/// Forgets a sender or domain permission.
#[tauri::command]
#[specta::specta]
pub async fn remove_remote_permission(
    core: State<'_, CoreState>,
    pattern: String,
) -> Result<bool, CommandError> {
    Ok(core.0.remove_remote_permission(pattern).await?)
}
