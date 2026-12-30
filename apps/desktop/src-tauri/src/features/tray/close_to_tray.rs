//! Close to tray (10.5.4), as `closeToTray.mjs`: with `mail.closeToTray`
//! on, closing the last main window hides it instead. The webview's close
//! handler saves the session and then asks here, because Tauri gives the
//! close to the webview whenever it listens (it would destroy the window).
use tauri::{AppHandle, Manager, WebviewWindow};

use super::TrayPresence;
use super::prefs::{CLOSE_TO_TRAY, flag};
use crate::core_state::CoreState;
use crate::error::CommandError;

/// Whether a close of `window` should hide it: the setting is on, the tray
/// is there to bring it back, and it is the main window (reader windows
/// always close). mrvmail has one main window, so it is always the last.
#[must_use]
pub fn hides_on_close(label: &str, close_to_tray: bool, tray_shown: bool) -> bool {
    label == "main" && close_to_tray && tray_shown
}

// ANCHOR: close_to_tray
/// Hides `window` and answers `true` when closing it should only hide it;
/// `false` means the webview goes on and destroys it.
// Tauri fixes the signature, and every command answers a `Result`.
#[allow(clippy::unnecessary_wraps)]
#[tauri::command]
#[specta::specta]
pub async fn close_to_tray(app: AppHandle, window: WebviewWindow) -> Result<bool, CommandError> {
    let core = std::sync::Arc::clone(&app.state::<CoreState>().0);
    let tray_shown = app.state::<TrayPresence>().shown();
    let hide = hides_on_close(
        window.label(),
        flag(&core, CLOSE_TO_TRAY, false).await,
        tray_shown,
    );
    if hide {
        let _ = window.hide();
    }
    Ok(hide)
}
// ANCHOR_END: close_to_tray

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_main_window_hides_and_only_with_a_tray() {
        assert!(hides_on_close("main", true, true));
        assert!(!hides_on_close("main", false, true));
        assert!(!hides_on_close("main", true, false));
        assert!(!hides_on_close("reader-7", true, true));
    }
}
