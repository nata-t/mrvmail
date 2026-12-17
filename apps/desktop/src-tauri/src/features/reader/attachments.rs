use std::path::PathBuf;

use mrv_core::AttachmentOpen;
use mrv_types::{MessageId, OpenAttachmentOutcome, SavedAttachments};
use tauri::{AppHandle, State};

use crate::core_state::CoreState;
use crate::error::{CommandError, CommandErrorKind};
use crate::navigation::open_path_outside;

// ANCHOR: open_attachment
/// Opens an attachment in the system app for its type, from the cache. A
/// file that could run as a program comes back as `needs_confirmation`
/// until the UI asks again with `confirmed`.
#[tauri::command]
#[specta::specta]
pub async fn open_attachment(
    app: AppHandle,
    core: State<'_, CoreState>,
    id: i64,
    confirmed: bool,
) -> Result<OpenAttachmentOutcome, CommandError> {
    match core.0.prepare_open(id, confirmed).await? {
        AttachmentOpen::NeedsConfirmation(file_name) => {
            Ok(OpenAttachmentOutcome::NeedsConfirmation { file_name })
        }
        AttachmentOpen::Ready(path) => {
            open_path_outside(&app, &path).map_err(|message| CommandError {
                kind: CommandErrorKind::Internal,
                message,
            })?;
            Ok(OpenAttachmentOutcome::Opened)
        }
    }
}
// ANCHOR_END: open_attachment

/// Saves one attachment at the path the save dialog returned.
#[tauri::command]
#[specta::specta]
pub async fn save_attachment(
    core: State<'_, CoreState>,
    id: i64,
    path: String,
) -> Result<(), CommandError> {
    Ok(core.0.save_attachment(id, PathBuf::from(path)).await?)
}

/// Saves every listed attachment of a message into the folder the dialog
/// returned, never replacing a file that is there.
#[tauri::command]
#[specta::specta]
pub async fn save_all_attachments(
    core: State<'_, CoreState>,
    message_id: MessageId,
    dir: String,
) -> Result<SavedAttachments, CommandError> {
    let files = core
        .0
        .save_all_attachments(message_id, PathBuf::from(&dir))
        .await?;
    Ok(SavedAttachments { dir, files })
}
