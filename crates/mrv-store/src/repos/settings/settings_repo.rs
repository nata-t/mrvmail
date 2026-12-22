use rusqlite::{Connection, OptionalExtension, params};

use super::SettingScope;
use crate::StoreError;

/// Reads one setting's JSON text, or `None` if it was never set.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn get_setting(
    conn: &Connection,
    scope: &SettingScope,
    key: &str,
) -> Result<Option<String>, StoreError> {
    let sql = "SELECT value FROM settings WHERE scope = ?1 AND key = ?2";
    let value = conn
        .query_row(sql, params![scope.as_db_key(), key], |row| row.get(0))
        .optional()?;
    Ok(value)
}

// ANCHOR: set_setting
/// Stores one setting's JSON text, replacing any earlier value. The caller
/// (`SettingsService` in mrv-core) checks the key and the JSON.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn set_setting(
    conn: &Connection,
    scope: &SettingScope,
    key: &str,
    json: &str,
) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO settings (scope, key, value) VALUES (?1, ?2, ?3)
         ON CONFLICT (scope, key) DO UPDATE SET value = excluded.value",
        params![scope.as_db_key(), key, json],
    )?;
    Ok(())
}
// ANCHOR_END: set_setting

/// Removes one setting. Returns whether it existed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails.
pub fn delete_setting(
    conn: &Connection,
    scope: &SettingScope,
    key: &str,
) -> Result<bool, StoreError> {
    let sql = "DELETE FROM settings WHERE scope = ?1 AND key = ?2";
    let removed = conn.execute(sql, params![scope.as_db_key(), key])?;
    Ok(removed > 0)
}

/// Every setting stored in `scope`, as `(key, JSON text)` sorted by key.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn list_settings(
    conn: &Connection,
    scope: &SettingScope,
) -> Result<Vec<(String, String)>, StoreError> {
    let mut stmt =
        conn.prepare_cached("SELECT key, value FROM settings WHERE scope = ?1 ORDER BY key")?;
    let rows = stmt.query_map([scope.as_db_key()], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Removes every setting in `scope`, as when its account or identity is
/// removed. Returns how many there were.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails.
pub fn delete_scope(conn: &Connection, scope: &SettingScope) -> Result<usize, StoreError> {
    Ok(conn.execute("DELETE FROM settings WHERE scope = ?1", [scope.as_db_key()])?)
}

#[cfg(test)]
mod tests {
    use mrv_types::AccountId;

    use super::*;
    use crate::db::{migrate, open_database};

    fn migrated() -> (tempfile::TempDir, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        migrate(&mut conn).unwrap();
        (dir, conn)
    }

    #[test]
    fn missing_setting_reads_as_none() {
        let (_dir, conn) = migrated();
        assert_eq!(
            get_setting(&conn, &SettingScope::App, "ui.tabs").unwrap(),
            None
        );
    }

    #[test]
    fn set_setting_upserts() {
        let (_dir, conn) = migrated();
        set_setting(&conn, &SettingScope::App, "ui.theme", r#""light""#).unwrap();
        set_setting(&conn, &SettingScope::App, "ui.theme", r#""dark""#).unwrap();
        let value = get_setting(&conn, &SettingScope::App, "ui.theme").unwrap();
        assert_eq!(value.as_deref(), Some(r#""dark""#));
    }

    #[test]
    fn settings_scopes_are_independent() {
        let (_dir, conn) = migrated();
        let account = SettingScope::Account(AccountId(3));
        set_setting(&conn, &SettingScope::App, "ui.panes", "[1]").unwrap();
        set_setting(&conn, &account, "ui.panes", "[2]").unwrap();
        let app = get_setting(&conn, &SettingScope::App, "ui.panes").unwrap();
        let acct = get_setting(&conn, &account, "ui.panes").unwrap();
        assert_eq!(
            (app.as_deref(), acct.as_deref()),
            (Some("[1]"), Some("[2]"))
        );
        let other = SettingScope::Account(AccountId(4));
        assert_eq!(get_setting(&conn, &other, "ui.panes").unwrap(), None);
    }

    #[test]
    fn delete_setting_reports_whether_it_existed() {
        let (_dir, conn) = migrated();
        set_setting(&conn, &SettingScope::App, "ui.sidebar", "{}").unwrap();
        assert!(delete_setting(&conn, &SettingScope::App, "ui.sidebar").unwrap());
        assert!(!delete_setting(&conn, &SettingScope::App, "ui.sidebar").unwrap());
        assert_eq!(
            get_setting(&conn, &SettingScope::App, "ui.sidebar").unwrap(),
            None
        );
    }

    #[test]
    fn a_scope_lists_and_deletes_only_its_own_settings() {
        let (_dir, conn) = migrated();
        let account = SettingScope::Account(AccountId(3));
        set_setting(&conn, &account, "server.check_every_minutes", "5").unwrap();
        set_setting(&conn, &account, "imap.use_idle", "false").unwrap();
        set_setting(&conn, &SettingScope::App, "ui.theme", r#""dark""#).unwrap();
        let listed = list_settings(&conn, &account).unwrap();
        let keys: Vec<_> = listed.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["imap.use_idle", "server.check_every_minutes"]);
        assert_eq!(delete_scope(&conn, &account).unwrap(), 2);
        assert_eq!(list_settings(&conn, &account).unwrap(), []);
        assert_eq!(list_settings(&conn, &SettingScope::App).unwrap().len(), 1);
    }
}
