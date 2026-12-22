use std::time::Duration;

use mrv_store::{SettingScope, StoreError, get_setting};
use rusqlite::Connection;
use serde_json::Value;

use crate::{AutoconfigOptions, GuessOptions};

/// `autoconfig.use_ispdb`: ask Thunderbird's ISPDB (decision 0022).
pub const USE_ISPDB: &str = "autoconfig.use_ispdb";
/// `autoconfig.send_email_address`
/// (`mailnews.auto_config.fetchFromISP.sendEmailAddress`).
pub const SEND_EMAIL_ADDRESS: &str = "autoconfig.send_email_address";
/// `autoconfig.ispdb_url` (`mailnews.auto_config_url`).
pub const ISPDB_URL: &str = "autoconfig.ispdb_url";
/// `autoconfig.guess_timeout_s` (`mailnews.auto_config.guess.timeout`).
pub const GUESS_TIMEOUT_S: &str = "autoconfig.guess_timeout_s";
/// `autoconfig.guess_ssl_only` (`mailnews.auto_config.guess.sslOnly`).
pub const GUESS_SSL_ONLY: &str = "autoconfig.guess_ssl_only";

/// The longest probe timeout accepted, in seconds.
const MAX_GUESS_TIMEOUT_S: u64 = 120;

// ANCHOR: setup_options
/// The lookup and guessing options from the app-scope `autoconfig.*` keys;
/// a key never set, or set to a value of the wrong kind, keeps its default.
///
/// # Errors
///
/// [`StoreError`] if the settings can't be read.
pub fn setup_options(conn: &Connection) -> Result<(AutoconfigOptions, GuessOptions), StoreError> {
    let read = |key: &str| -> Result<Option<Value>, StoreError> {
        let text = get_setting(conn, &SettingScope::App, key)?;
        Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
    };
    let mut autoconfig = AutoconfigOptions::default();
    let mut guess = GuessOptions::default();
    if let Some(on) = read(USE_ISPDB)?.as_ref().and_then(Value::as_bool) {
        autoconfig.use_ispdb = on;
    }
    if let Some(on) = read(SEND_EMAIL_ADDRESS)?.as_ref().and_then(Value::as_bool) {
        autoconfig.send_email_address = on;
    }
    if let Some(url) = read(ISPDB_URL)?.as_ref().and_then(Value::as_str)
        && url.starts_with("https://")
    {
        url.clone_into(&mut autoconfig.ispdb_url);
    }
    let timeout = read(GUESS_TIMEOUT_S)?.as_ref().and_then(Value::as_u64);
    if let Some(seconds) = timeout.filter(|s| (1..=MAX_GUESS_TIMEOUT_S).contains(s)) {
        guess.timeout = Duration::from_secs(seconds);
    }
    if let Some(on) = read(GUESS_SSL_ONLY)?.as_ref().and_then(Value::as_bool) {
        guess.ssl_only = on;
    }
    Ok((autoconfig, guess))
}
// ANCHOR_END: setup_options

#[cfg(test)]
mod tests {
    use mrv_store::{Store, set_setting};

    use super::*;
    use crate::DEFAULT_ISPDB_URL;

    async fn options_with(
        pairs: &[(&'static str, &'static str)],
    ) -> (AutoconfigOptions, GuessOptions) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
        let pairs = pairs.to_vec();
        store
            .writer()
            .write(move |tx| {
                for (key, json) in pairs {
                    set_setting(tx, &SettingScope::App, key, json)?;
                }
                Ok(())
            })
            .await
            .unwrap();
        store.readers().read(setup_options).await.unwrap()
    }

    #[tokio::test]
    async fn unset_keys_keep_thunderbirds_defaults() {
        let (autoconfig, guess) = options_with(&[]).await;
        assert!(autoconfig.use_ispdb && autoconfig.send_email_address);
        assert_eq!(autoconfig.ispdb_url, DEFAULT_ISPDB_URL);
        assert_eq!(guess, GuessOptions::default());
    }

    #[tokio::test]
    async fn the_five_keys_change_the_options() {
        let (autoconfig, guess) = options_with(&[
            (USE_ISPDB, "false"),
            (SEND_EMAIL_ADDRESS, "false"),
            (ISPDB_URL, r#""https://ispdb.example/v1/""#),
            (GUESS_TIMEOUT_S, "3"),
            (GUESS_SSL_ONLY, "true"),
        ])
        .await;
        assert!(!autoconfig.use_ispdb && !autoconfig.send_email_address);
        assert_eq!(autoconfig.ispdb_url, "https://ispdb.example/v1/");
        assert_eq!(guess.timeout, Duration::from_secs(3));
        assert!(guess.ssl_only);
    }

    #[tokio::test]
    async fn bad_values_are_ignored() {
        let (autoconfig, guess) = options_with(&[
            (USE_ISPDB, r#""no""#),
            (ISPDB_URL, r#""http://plain.example/""#),
            (GUESS_TIMEOUT_S, "0"),
            (GUESS_SSL_ONLY, "{not json"),
        ])
        .await;
        assert!(autoconfig.use_ispdb);
        assert_eq!(autoconfig.ispdb_url, DEFAULT_ISPDB_URL);
        assert_eq!(guess, GuessOptions::default());
    }
}
