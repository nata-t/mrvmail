use mrv_types::MessageId;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::core_state::CoreState;
use crate::error::{CommandError, CommandErrorKind};
use crate::navigation::on_new_window;

/// A reader window's label: one window per message.
#[must_use]
pub fn reader_label(id: MessageId) -> String {
    format!("reader-{}", id.0)
}

// ANCHOR: open_reader_window
/// Opens message `message_id` in its own window, titled with its subject
/// (`openMessageInNewWindow`), or focuses the window it already has. The
/// window loads the app with `?window=reader`, which shows only the reader,
/// and its capability (`reader-window.json`) grants only the reader's commands.
#[tauri::command]
#[specta::specta]
pub async fn open_reader_window(
    app: AppHandle,
    core: State<'_, CoreState>,
    message_id: MessageId,
) -> Result<(), CommandError> {
    let label = reader_label(message_id);
    if let Some(window) = app.get_webview_window(&label) {
        return window.set_focus().map_err(|e| internal(&e));
    }
    let detail = core.0.message_detail(message_id).await?;
    let title = detail
        .header
        .subject
        .unwrap_or_else(|| "(no subject)".to_owned());
    let page = format!("index.html?window=reader&message={}", message_id.0);
    WebviewWindowBuilder::new(&app, label, WebviewUrl::App(page.into()))
        .title(title)
        .inner_size(860.0, 720.0)
        .on_new_window(on_new_window(app.clone()))
        .build()
        .map_err(|e| internal(&e))?;
    Ok(())
}
// ANCHOR_END: open_reader_window

fn internal(error: &tauri::Error) -> CommandError {
    CommandError {
        kind: CommandErrorKind::Internal,
        message: error.to_string(),
    }
}
