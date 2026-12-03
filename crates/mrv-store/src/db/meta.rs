use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;

/// Records when this database was created and by which core version. Existing
/// rows are kept, so only the first open writes them.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn ensure_created_meta(conn: &Connection, core_version: &str) -> Result<(), StoreError> {
    conn.execute(
        "INSERT OR IGNORE INTO app_meta (key, value)
         VALUES ('created_at', ?1), ('core_version_at_create', ?2)",
        params![unix_millis().to_string(), core_version],
    )?;
    Ok(())
}

/// Reads one `app_meta` value.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn read_meta(conn: &Connection, key: &str) -> Result<Option<String>, StoreError> {
    let sql = "SELECT value FROM app_meta WHERE key = ?1";
    Ok(conn.query_row(sql, [key], |row| row.get(0)).optional()?)
}

/// Milliseconds since the Unix epoch, the timestamp format in 06-data-model.
/// A clock set before 1970 reads as 0 rather than failing the open.
fn unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{migrate, open_database};

    #[test]
    fn writes_created_meta_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        migrate(&mut conn).unwrap();
        ensure_created_meta(&conn, "0.1.0").unwrap();
        let created = read_meta(&conn, "created_at").unwrap().unwrap();

        ensure_created_meta(&conn, "9.9.9").unwrap();
        assert_eq!(read_meta(&conn, "created_at").unwrap(), Some(created));
        assert_eq!(
            read_meta(&conn, "core_version_at_create")
                .unwrap()
                .as_deref(),
            Some("0.1.0")
        );
        assert_eq!(read_meta(&conn, "missing").unwrap(), None);
    }
}
