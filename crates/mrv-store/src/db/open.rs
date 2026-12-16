use std::path::Path;

use rusqlite::Connection;

use crate::StoreError;

// Per-connection settings from 06-data-model. `cache_size` (about 200 MB) is
// Panorama's value (TB/mailnews/db/panorama/src/DatabaseCore.cpp). Within one
// process the writer actor means writes never collide; `busy_timeout` covers
// a second process, such as `mrv import` while the app is open, by waiting up
// to five seconds for the other writer instead of failing at once.
// `mmap_size` lets SQLite read the file through memory mapping, not a copy of
// each page: a fresh process opening a large folder reads much of the
// database at once (B1, B2; 4.9.5).
const CONNECTION_PRAGMAS: &str = "
    PRAGMA busy_timeout = 5000;
    PRAGMA synchronous = NORMAL;
    PRAGMA foreign_keys = ON;
    PRAGMA cache_size = -200000;
    PRAGMA temp_store = MEMORY;
    PRAGMA mmap_size = 268435456;
";

// ANCHOR: open_database
/// Opens the database at `path`, creating the file if it doesn't exist, and
/// applies the pragmas every mrvmail connection uses.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the file can't be opened or a pragma fails, and
/// [`StoreError::WalUnavailable`] if SQLite refuses WAL mode.
pub fn open_database(path: &Path) -> Result<Connection, StoreError> {
    let conn = Connection::open(path)?;
    enable_wal(&conn)?;
    conn.execute_batch(CONNECTION_PRAGMAS)?;
    Ok(conn)
}
// ANCHOR_END: open_database

/// WAL is stored in the file, so Panorama sets it only at creation. Setting it
/// on every open costs nothing and repairs a file created some other way.
fn enable_wal(conn: &Connection) -> Result<(), StoreError> {
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    if mode.eq_ignore_ascii_case("wal") {
        return Ok(());
    }
    Err(StoreError::WalUnavailable(mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pragma(conn: &Connection, name: &str) -> String {
        let sql = format!("PRAGMA {name}");
        conn.query_row(&sql, [], |row| row.get::<_, rusqlite::types::Value>(0))
            .map(|value| match value {
                rusqlite::types::Value::Integer(n) => n.to_string(),
                rusqlite::types::Value::Text(s) => s,
                other => format!("{other:?}"),
            })
            .unwrap()
    }

    #[test]
    fn opens_a_new_file_in_wal_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mrvmail.sqlite");
        let conn = open_database(&path).unwrap();
        assert_eq!(pragma(&conn, "journal_mode"), "wal");
        assert!(path.exists());
    }

    #[test]
    fn applies_the_connection_pragmas() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open_database(&dir.path().join("mrvmail.sqlite")).unwrap();
        assert_eq!(pragma(&conn, "synchronous"), "1"); // NORMAL
        assert_eq!(pragma(&conn, "foreign_keys"), "1");
        assert_eq!(pragma(&conn, "cache_size"), "-200000");
        assert_eq!(pragma(&conn, "temp_store"), "2"); // MEMORY
        assert_eq!(pragma(&conn, "busy_timeout"), "5000");
    }

    #[test]
    fn reopening_keeps_wal_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mrvmail.sqlite");
        drop(open_database(&path).unwrap());
        let conn = open_database(&path).unwrap();
        assert_eq!(pragma(&conn, "journal_mode"), "wal");
    }

    #[test]
    fn reports_when_wal_is_unavailable() {
        // An in-memory database can only use the "memory" journal mode.
        let err = open_database(Path::new(":memory:")).unwrap_err();
        assert!(matches!(err, StoreError::WalUnavailable(mode) if mode == "memory"));
    }
}
