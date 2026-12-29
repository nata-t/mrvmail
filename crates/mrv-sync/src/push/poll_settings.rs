//! How an account's other folders are checked (10.2.1), from settings in
//! scope `account:<id>` with Thunderbird's defaults.
use std::sync::Arc;
use std::time::Duration;

use mrv_store::{SettingScope, Store, list_settings};
use mrv_types::AccountId;
use serde_json::Value;

use crate::SyncError;

// ANCHOR: poll_settings
/// The poll loop's settings for one account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollSettings {
    /// `server.check_every_minutes`, 10 (`mail.server.default.check_time`).
    pub check_interval: Duration,
    /// `sync.poll_jitter`, on (`mail.biff.add_interval_jitter`).
    pub add_jitter: bool,
    /// `sync.use_status`, on (`mail.imap.use_status_for_biff`): probe with
    /// `STATUS` and sync only the folders that changed.
    pub use_status: bool,
    /// `sync.visible_folder_interval_s`, 120: the folder open in the UI is
    /// probed this often.
    pub visible_folder_interval: Duration,
}
// ANCHOR_END: poll_settings

impl Default for PollSettings {
    fn default() -> Self {
        Self {
            check_interval: Duration::from_mins(10),
            add_jitter: true,
            use_status: true,
            visible_folder_interval: Duration::from_secs(120),
        }
    }
}

impl PollSettings {
    /// The account's settings; a missing or unreadable value keeps its
    /// default. Intervals are at least one minute and ten seconds.
    ///
    /// # Errors
    ///
    /// When the store can't be read.
    pub async fn load(store: &Arc<Store>, account: AccountId) -> Result<Self, SyncError> {
        let stored = store
            .readers()
            .read(move |conn| list_settings(conn, &SettingScope::Account(account)))
            .await?;
        Ok(Self::from_stored(&stored))
    }

    fn from_stored(stored: &[(String, String)]) -> Self {
        let value = |key: &str| {
            let (_, text) = stored.iter().find(|(k, _)| k == key)?;
            serde_json::from_str::<Value>(text).ok()
        };
        let defaults = Self::default();
        let minutes = value("server.check_every_minutes").and_then(|v| v.as_u64());
        let visible = value("sync.visible_folder_interval_s").and_then(|v| v.as_u64());
        Self {
            check_interval: minutes
                .map_or(defaults.check_interval, |m| Duration::from_mins(m.max(1))),
            add_jitter: value("sync.poll_jitter")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            use_status: value("sync.use_status")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            visible_folder_interval: visible.map_or(defaults.visible_folder_interval, |s| {
                Duration::from_secs(s.max(10))
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use mrv_store::set_setting;

    use super::*;
    use crate::folder_sync::apply::tests::store_with_account;

    #[tokio::test]
    async fn poll_settings_default_to_thunderbirds() {
        let (_dir, store, account) = store_with_account().await;
        let settings = PollSettings::load(&store, account).await.unwrap();
        assert_eq!(settings, PollSettings::default());
        assert_eq!(settings.check_interval, Duration::from_mins(10));
        assert!(settings.add_jitter && settings.use_status);
        assert_eq!(settings.visible_folder_interval, Duration::from_secs(120));
    }

    #[tokio::test]
    async fn poll_settings_read_overrides_and_clamp_them() {
        let (_dir, store, account) = store_with_account().await;
        let pairs = [
            ("server.check_every_minutes", "0"),
            ("sync.poll_jitter", "false"),
            ("sync.use_status", "false"),
            ("sync.visible_folder_interval_s", "45"),
        ];
        store
            .writer()
            .write(move |tx| {
                for (key, value) in pairs {
                    set_setting(tx, &SettingScope::Account(account), key, value)?;
                }
                Ok(())
            })
            .await
            .unwrap();
        let settings = PollSettings::load(&store, account).await.unwrap();
        let want = PollSettings {
            check_interval: Duration::from_mins(1),
            add_jitter: false,
            use_status: false,
            visible_folder_interval: Duration::from_secs(45),
        };
        assert_eq!(settings, want);
    }

    #[test]
    fn poll_settings_ignore_values_of_the_wrong_type() {
        let stored = [("sync.use_status".to_owned(), "\"yes\"".to_owned())];
        assert!(PollSettings::from_stored(&stored).use_status);
    }
}
