//! The tray icon and its menu (10.5.1): Show mrvmail, Check mail now and
//! Quit. Thunderbird's tray menu has only Quit (`sys_tray/src/actions.rs`).
use tauri::image::Image;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::core_state::CoreState;

/// The tray's id, for `AppHandle::tray_by_id`.
pub const TRAY_ID: &str = "main";
const SHOW: &str = "show";
const CHECK: &str = "check";
const QUIT: &str = "quit";

/// The app icon the badge is drawn on.
pub const ICON_PNG: &[u8] = include_bytes!("../../../icons/128x128.png");

// ANCHOR: build_tray
/// Builds the tray. A left click toggles the main window (the `linux-ksni`
/// backend reports it; libappindicator could not).
///
/// # Errors
///
/// When the icon or the menu can't be made.
pub fn build_tray(app: &AppHandle) -> tauri::Result<TrayIcon> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, SHOW, "Show mrvmail", true, None::<&str>)?,
            &MenuItem::with_id(app, CHECK, "Check mail now", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, QUIT, "Quit", true, None::<&str>)?,
        ],
    )?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(ICON_PNG)?)
        .tooltip("mrvmail")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu(app, &event))
        .on_tray_icon_event(|tray, event| on_click(tray, &event))
        .build(app)
}
// ANCHOR_END: build_tray

fn on_menu(app: &AppHandle, event: &MenuEvent) {
    match event.id().as_ref() {
        SHOW => show_main(app),
        // "Check mail now" is `sync_now_all`: every account polls at once.
        CHECK => {
            let queued = app.state::<CoreState>().0.sync().sync_now_all();
            tracing::debug!(queued, "check mail now, from the tray");
        }
        QUIT => app.exit(0),
        _ => {}
    }
}

fn on_click(tray: &TrayIcon, event: &TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        ..
    } = event
    {
        toggle_main(tray.app_handle());
    }
}

/// Brings the main window up, from the tray or a notification.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Hides a window that is up and focused; shows any other.
fn toggle_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let up = window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false);
    if up {
        let _ = window.hide();
    } else {
        show_main(app);
    }
}
