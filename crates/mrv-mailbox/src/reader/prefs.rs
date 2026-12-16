use mrv_store::{SettingScope, StoreError, get_setting};
use rusqlite::Connection;

/// The reader's settings (scope `app`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReaderPrefs {
    /// `reading.prefer_plaintext` (`mailnews.display.prefer_plaintext`):
    /// show the plain-text alternative when there is one.
    pub prefer_plaintext: bool,
    /// `reading.show_all_headers`: list the less common header fields too.
    pub show_all_headers: bool,
}

impl ReaderPrefs {
    /// Reads the `reading.*` settings; a missing or malformed value is
    /// `false`, Thunderbird's default for both.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the settings can't be read.
    pub fn load(conn: &Connection) -> Result<Self, StoreError> {
        let flag = |key| -> Result<bool, StoreError> {
            let text = get_setting(conn, &SettingScope::App, key)?;
            Ok(text.is_some_and(|t| t.trim() == "true"))
        };
        Ok(Self {
            prefer_plaintext: flag("reading.prefer_plaintext")?,
            show_all_headers: flag("reading.show_all_headers")?,
        })
    }
}
