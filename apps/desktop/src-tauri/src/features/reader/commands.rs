use mrv_core::CoreError;
use mrv_types::{MessageDetail, MessageId};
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
