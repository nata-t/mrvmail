use mrv_store::{SettingScope, StoreError, get_setting};
use rusqlite::Connection;
use serde_json::Value;

// ANCHOR: threading_prefs
/// How messages are grouped into threads. The defaults are Thunderbird's
/// (`TB/mailnews/mailnews.js`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadingPrefs {
    /// `mail.strict_threading`: never group by subject, only by references.
    pub strict: bool,
    /// `mail.correct_threading`: a late-arriving parent adopts the replies
    /// already filed under it.
    pub correct: bool,
    /// `mail.thread_without_re`: when subject grouping is on, also group
    /// subjects that had no reply prefix.
    pub without_re: bool,
    /// `mailnews.localizedRe`: extra reply prefixes, such as `AW` or `SV`.
    pub localized_re: Vec<String>,
}

impl Default for ThreadingPrefs {
    fn default() -> Self {
        Self {
            strict: true,
            correct: true,
            without_re: false,
            localized_re: Vec::new(),
        }
    }
}
// ANCHOR_END: threading_prefs

impl ThreadingPrefs {
    /// Reads the `threading.*` settings (scope `app`). A missing or malformed
    /// value keeps its default, as a bad saved setting never stops the app.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the settings can't be read.
    pub fn load(conn: &Connection) -> Result<Self, StoreError> {
        let read = |key| -> Result<Option<Value>, StoreError> {
            let text = get_setting(conn, &SettingScope::App, key)?;
            Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
        };
        let defaults = Self::default();
        let flag =
            |value: Option<Value>, default| value.and_then(|v| v.as_bool()).unwrap_or(default);
        Ok(Self {
            strict: flag(read("threading.strict")?, defaults.strict),
            correct: flag(read("threading.correct")?, defaults.correct),
            without_re: flag(read("threading.without_re")?, defaults.without_re),
            localized_re: read("threading.localized_re")?
                .and_then(|v| v.as_str().map(split_prefixes))
                .unwrap_or_default(),
        })
    }
}

/// `"AW,SV"` → `["AW", "SV"]`, as Thunderbird splits `mailnews.localizedRe`.
/// Empty entries are dropped; spaces are kept, since prefixes match exactly.
fn split_prefixes(list: &str) -> Vec<String> {
    list.split(',')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mrv_store::{open_database, set_setting};

    fn migrated() -> (tempfile::TempDir, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db.sqlite");
        drop(mrv_store::Store::open(&path, "test").unwrap());
        (dir, open_database(&path).unwrap())
    }

    #[test]
    fn defaults_match_thunderbird() {
        let prefs = ThreadingPrefs::default();
        assert!(prefs.strict && prefs.correct && !prefs.without_re);
        assert_eq!(prefs.localized_re, Vec::<String>::new());
        let (_dir, conn) = migrated();
        assert_eq!(ThreadingPrefs::load(&conn).unwrap(), prefs);
    }

    #[test]
    fn settings_override_the_defaults() {
        let (_dir, conn) = migrated();
        for (key, json) in [
            ("threading.strict", "false"),
            ("threading.without_re", "true"),
            ("threading.localized_re", "\"AW,SV,,ÆØÅ\""),
        ] {
            set_setting(&conn, &SettingScope::App, key, json).unwrap();
        }
        let prefs = ThreadingPrefs::load(&conn).unwrap();
        assert!(!prefs.strict && prefs.correct && prefs.without_re);
        assert_eq!(prefs.localized_re, ["AW", "SV", "ÆØÅ"]);
    }

    #[test]
    fn a_malformed_value_keeps_the_default() {
        let (_dir, conn) = migrated();
        set_setting(&conn, &SettingScope::App, "threading.correct", "\"yes\"").unwrap();
        set_setting(&conn, &SettingScope::App, "threading.strict", "{not json").unwrap();
        assert_eq!(
            ThreadingPrefs::load(&conn).unwrap(),
            ThreadingPrefs::default()
        );
    }
}
