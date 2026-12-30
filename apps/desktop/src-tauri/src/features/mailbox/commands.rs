use mrv_core::CoreError;
use mrv_types::{FolderNode, MessageId, ThreadId, ViewHandle, ViewOptions, ViewSpec, ViewWindow};
use tauri::State;

use crate::core_state::CoreState;
use crate::error::CommandError;

// Thin wrappers: each forwards to the mailbox service in mrv-core.
// Tauri hands commands their arguments by value, hence the allow below.

/// The sidebar's folders: one root per account, with its folders below.
#[tauri::command]
#[specta::specta]
pub async fn list_folders(core: State<'_, CoreState>) -> Result<Vec<FolderNode>, CommandError> {
    Ok(core
        .0
        .mailbox()
        .list_folders()
        .await
        .map_err(CoreError::from)?)
}

/// Opens a message list and returns its handle.
#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub async fn open_view(
    core: State<'_, CoreState>,
    spec: ViewSpec,
    options: ViewOptions,
) -> Result<ViewHandle, CommandError> {
    // The open folder is probed more often (10.2.4).
    let folder = match &spec {
        ViewSpec::Folder(id) => Some(*id),
        _ => None,
    };
    core.0.sync().folder_opened(folder);
    // Looking at a folder ends "new" for its mail (10.4.2).
    if let Some(id) = folder
        && let Err(error) = core.0.mailbox().clear_new(id).await
    {
        tracing::warn!(%error, "couldn't clear the New flag");
    }
    Ok(core
        .0
        .mailbox()
        .views()
        .open_view(spec, options)
        .await
        .map_err(CoreError::from)?)
}

/// Changes a list's sort or grouping; returns its new row count.
#[tauri::command]
#[specta::specta]
pub async fn update_view(
    core: State<'_, CoreState>,
    handle: ViewHandle,
    options: ViewOptions,
) -> Result<u32, CommandError> {
    Ok(core
        .0
        .mailbox()
        .views()
        .update_view(handle, options)
        .await
        .map_err(CoreError::from)?)
}

/// Opens or closes one thread; returns the list's new row count.
#[tauri::command]
#[specta::specta]
pub async fn set_thread_expanded(
    core: State<'_, CoreState>,
    handle: ViewHandle,
    thread: ThreadId,
    expanded: bool,
) -> Result<u32, CommandError> {
    let views = core.0.mailbox().views();
    Ok(views
        .set_thread_expanded(handle, thread, expanded)
        .await
        .map_err(CoreError::from)?)
}

/// Opens or closes every thread; returns the list's new row count.
#[tauri::command]
#[specta::specta]
pub async fn set_all_threads_expanded(
    core: State<'_, CoreState>,
    handle: ViewHandle,
    expanded: bool,
) -> Result<u32, CommandError> {
    let views = core.0.mailbox().views();
    Ok(views
        .set_all_threads_expanded(handle, expanded)
        .await
        .map_err(CoreError::from)?)
}

/// Up to `limit` rows of a list, starting at `offset`.
#[tauri::command]
#[specta::specta]
pub async fn view_window(
    core: State<'_, CoreState>,
    handle: ViewHandle,
    offset: u32,
    limit: u32,
) -> Result<ViewWindow, CommandError> {
    Ok(core
        .0
        .mailbox()
        .views()
        .view_window(handle, offset, limit)
        .await
        .map_err(CoreError::from)?)
}

/// How many rows a list has.
#[tauri::command]
#[specta::specta]
pub async fn view_count(
    core: State<'_, CoreState>,
    handle: ViewHandle,
) -> Result<u32, CommandError> {
    Ok(core
        .0
        .mailbox()
        .views()
        .view_count(handle)
        .await
        .map_err(CoreError::from)?)
}

// ANCHOR: view_position_command
/// Where `message_id`'s row is now; the list keeps its scroll anchor with
/// it after a live change (10.6.1).
#[tauri::command]
#[specta::specta]
pub async fn view_position(
    core: State<'_, CoreState>,
    handle: ViewHandle,
    message_id: MessageId,
) -> Result<Option<u32>, CommandError> {
    Ok(core
        .0
        .mailbox()
        .view_position(handle, message_id)
        .await
        .map_err(CoreError::from)?)
}
// ANCHOR_END: view_position_command

/// Closes a list. Closing one that isn't open is fine.
#[tauri::command]
#[specta::specta]
pub async fn close_view(
    core: State<'_, CoreState>,
    handle: ViewHandle,
) -> Result<(), CommandError> {
    core.0.mailbox().views().close_view(handle).await;
    Ok(())
}
