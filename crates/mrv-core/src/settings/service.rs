use std::sync::Arc;

use mrv_store::{SettingScope, Store, get_setting, set_setting};
use serde_json::Value;

use super::SettingKey;
use crate::{CoreError, CoreEvent, EventBus};

/// Largest value accepted, measured as serialized JSON.
pub const MAX_SETTING_BYTES: usize = 256 * 1024;

/// Reads and writes settings as JSON, and announces every write.
pub struct SettingsService {
    store: Arc<Store>,
    events: EventBus,
}

impl SettingsService {
    pub(crate) fn new(store: Arc<Store>, events: EventBus) -> Self {
        Self { store, events }
    }

    /// The stored value, or `None` if it was never set. A stored value that
    /// isn't JSON also reads as `None`: bad saved state means "no state",
    /// never a failure (as Thunderbird treats a bad session file).
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the database can't be read.
    pub async fn get(
        &self,
        scope: &SettingScope,
        key: &SettingKey,
    ) -> Result<Option<Value>, CoreError> {
        let (owned_scope, owned_key) = (*scope, key.clone());
        let raw = self
            .store
            .readers()
            .read(move |c| get_setting(c, &owned_scope, owned_key.as_str()))
            .await?;
        Ok(raw.and_then(|text| parse_stored(&text, scope, key)))
    }

    // ANCHOR: settings_service_set
    /// Stores `value`, then emits [`CoreEvent::SettingChanged`].
    ///
    /// # Errors
    ///
    /// [`CoreError::SettingTooLarge`] over [`MAX_SETTING_BYTES`], or
    /// [`CoreError::Store`] if the write fails.
    pub async fn set(
        &self,
        scope: &SettingScope,
        key: &SettingKey,
        value: &Value,
    ) -> Result<(), CoreError> {
        let json = value.to_string();
        if json.len() > MAX_SETTING_BYTES {
            return Err(CoreError::SettingTooLarge {
                key: key.as_str().to_owned(),
                bytes: json.len(),
            });
        }
        let (owned_scope, owned_key) = (*scope, key.clone());
        self.store
            .writer()
            .write(move |tx| set_setting(tx, &owned_scope, owned_key.as_str(), &json))
            .await?;
        self.events.emit(CoreEvent::SettingChanged {
            scope: scope.as_db_key(),
            key: key.as_str().to_owned(),
        });
        Ok(())
    }
    // ANCHOR_END: settings_service_set
}

fn parse_stored(text: &str, scope: &SettingScope, key: &SettingKey) -> Option<Value> {
    serde_json::from_str(text)
        .inspect_err(|error| {
            let scope = scope.as_db_key();
            tracing::warn!(%scope, key = key.as_str(), %error, "ignoring a stored setting that isn't JSON");
        })
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_stored_value_that_is_not_json_reads_as_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "0.1.0").unwrap());
        store
            .writer()
            .write(|tx| set_setting(tx, &SettingScope::App, "ui.tabs", "{not json"))
            .await
            .unwrap();
        let service = SettingsService::new(store, EventBus::new(4));
        let key = SettingKey::parse("ui.tabs").unwrap();
        assert_eq!(service.get(&SettingScope::App, &key).await.unwrap(), None);
    }
}
