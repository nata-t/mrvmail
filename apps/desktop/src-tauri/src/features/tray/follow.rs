//! The tray's background task: shows or hides the icon, keeps the autostart
//! entry in step, and redraws the badge as the unread total moves.
use std::sync::Arc;

use mrv_core::{Core, CoreEvent};
use tauri::image::Image;
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::Receiver;

use super::prefs::{SHOW_TRAY_ICON, START_AT_LOGIN, flag};
use super::tray::{ICON_PNG, show_main};
use super::{RgbaImage, TRAY_ID, TrayChange, TrayPresence, autostart, change_for, render_badge};

const WATCHER: &str = "org.kde.StatusNotifierWatcher";

pub(super) async fn run(app: AppHandle, core: Arc<Core>, mut heard: Receiver<CoreEvent>) {
    let base = base_icon();
    apply_visibility(&app, &core).await;
    if autostart::started_hidden() && !app.state::<TrayPresence>().shown() {
        // Started at login with no tray to click: show the window after all.
        show_main(&app);
    }
    sync_autostart(&core).await;
    loop {
        match change_for(heard.recv().await) {
            Some(Ok(TrayChange::Badge(count))) => draw(&app, base.as_ref(), count),
            Some(Ok(TrayChange::Visibility)) => apply_visibility(&app, &core).await,
            Some(Ok(TrayChange::Autostart)) => sync_autostart(&core).await,
            Some(Err(())) => return,
            None => {}
        }
    }
}

/// The icon shows when the setting is on and a tray host is running
/// (GNOME has none without the `AppIndicator` extension).
async fn apply_visibility(app: &AppHandle, core: &Core) {
    let shown = flag(core, SHOW_TRAY_ICON, true).await && host_running().await;
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(shown);
    }
    app.state::<TrayPresence>().set(shown);
}

async fn host_running() -> bool {
    let Ok(bus) = zbus::Connection::session().await else {
        return false;
    };
    let Ok(dbus) = zbus::fdo::DBusProxy::new(&bus).await else {
        return false;
    };
    let Ok(name) = zbus::names::BusName::try_from(WATCHER) else {
        return false;
    };
    dbus.name_has_owner(name).await.unwrap_or(false)
}

/// Release builds only: a debug binary started at login would look for
/// the Vite server.
async fn sync_autostart(core: &Core) {
    if cfg!(debug_assertions) {
        return;
    }
    let enabled = flag(core, START_AT_LOGIN, true).await;
    let (Some(config), Ok(exe)) = (dirs::config_dir(), std::env::current_exe()) else {
        return;
    };
    if let Err(error) = autostart::apply(&config, enabled, &exe) {
        tracing::warn!(%error, "couldn't update the autostart entry");
    }
}

fn base_icon() -> Option<RgbaImage> {
    let image = Image::from_bytes(ICON_PNG).ok()?;
    Some(RgbaImage {
        width: image.width(),
        height: image.height(),
        pixels: image.rgba().to_vec(),
    })
}

// ANCHOR: draw_badge
/// The badge into the tray icon, the count into its tooltip, and the
/// count onto the window for docks that show one.
fn draw(app: &AppHandle, base: Option<&RgbaImage>, count: u32) {
    let tooltip = match count {
        0 => "mrvmail".to_owned(),
        1 => "1 unread message".to_owned(),
        n => format!("{n} unread messages"),
    };
    if let (Some(tray), Some(base)) = (app.tray_by_id(TRAY_ID), base) {
        let icon = render_badge(base, count);
        let _ = tray.set_icon(Some(Image::new_owned(icon.pixels, icon.width, icon.height)));
        let _ = tray.set_tooltip(Some(tooltip));
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_badge_count((count > 0).then_some(i64::from(count)));
    }
}
// ANCHOR_END: draw_badge
