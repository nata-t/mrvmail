//! The tray's settings, all in scope `app`.
use mrv_core::{Core, SettingKey, SettingScope};

/// `mail.biff.show_tray_icon` (default `true`): whether the icon shows.
pub const SHOW_TRAY_ICON: &str = "notifications.show_tray_icon";
/// `mail.closeToTray` (default `false`): closing the window hides it.
pub const CLOSE_TO_TRAY: &str = "general.close_to_tray";
/// Start at login, in the tray (default `true`, the user's choice 2026-12-30).
pub const START_AT_LOGIN: &str = "general.start_at_login";

/// The switch `key`, or `default` when it was never set or can't be read.
pub async fn flag(core: &Core, key: &str, default: bool) -> bool {
    let Ok(key) = SettingKey::parse(key) else {
        return default;
    };
    match core.settings().get(&SettingScope::App, &key).await {
        Ok(Some(value)) => value.as_bool().unwrap_or(default),
        Ok(None) => default,
        Err(error) => {
            tracing::warn!(%error, key = key.as_str(), "couldn't read a tray setting");
            default
        }
    }
}
