//! The tray icon with the unread badge (10.5): built at launch, shown while
//! `notifications.show_tray_icon` is on and a `StatusNotifierItem` host is
//! running, redrawn on every `UnreadTotalChanged`.
mod autostart;
mod badge;
pub mod close_to_tray;
mod digits;
mod follow;
mod prefs;
// The plan names the file after the feature (10.5.1).
#[allow(clippy::module_inception)]
mod tray;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mrv_core::{Core, CoreEvent};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::error::RecvError;

pub use autostart::started_hidden;
use badge::{RgbaImage, render_badge};
pub use tray::show_main;
use tray::{TRAY_ID, build_tray};

/// Whether the tray icon is showing, so close-to-tray never hides the
/// window with no way back.
#[derive(Default)]
pub struct TrayPresence(AtomicBool);

impl TrayPresence {
    #[must_use]
    pub fn shown(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn set(&self, shown: bool) {
        self.0.store(shown, Ordering::Relaxed);
    }
}

/// Builds the tray (from `setup`, on the main thread) and follows the
/// unread total and the tray settings in the background.
pub fn start(app: &AppHandle, core: &Arc<Core>) {
    app.manage(TrayPresence::default());
    if let Err(error) = build_tray(app) {
        tracing::warn!(%error, "couldn't create the tray icon");
    }
    let heard = core.events().subscribe();
    tauri::async_runtime::spawn(follow::run(app.clone(), Arc::clone(core), heard));
}

/// What a core event asks of the tray.
enum TrayChange {
    Badge(u32),
    Visibility,
    Autostart,
}

fn change_for(event: Result<CoreEvent, RecvError>) -> Option<Result<TrayChange, ()>> {
    match event {
        Ok(CoreEvent::UnreadTotalChanged { count }) => Some(Ok(TrayChange::Badge(count))),
        Ok(CoreEvent::SettingChanged { key, .. }) if key == prefs::SHOW_TRAY_ICON => {
            Some(Ok(TrayChange::Visibility))
        }
        Ok(CoreEvent::SettingChanged { key, .. }) if key == prefs::START_AT_LOGIN => {
            Some(Ok(TrayChange::Autostart))
        }
        Err(RecvError::Closed) => Some(Err(())),
        Ok(_) | Err(RecvError::Lagged(_)) => None,
    }
}
