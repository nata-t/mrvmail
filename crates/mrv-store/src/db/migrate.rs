use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::StoreError;

// ANCHOR: migrations
/// Every migration, in order. Files are named `PPNN_<name>.sql` (phase, then
/// sequence) and are never edited once committed: a change is a new file.
const MIGRATION_LIST: &[M<'static>] = &[
    M::up(include_str!("../../migrations/0101_app_meta.sql")),
    M::up(include_str!("../../migrations/0301_settings.sql")),
    M::up(include_str!("../../migrations/0401_mail_core.sql")),
    M::up(include_str!("../../migrations/0402_threading.sql")),
    M::up(include_str!("../../migrations/0403_import_indexes.sql")),
    M::up(include_str!("../../migrations/0501_attachment_index.sql")),
    M::up(include_str!("../../migrations/0502_remote_content.sql")),
    M::up(include_str!("../../migrations/0601_accounts.sql")),
    M::up(include_str!("../../migrations/0801_folder_remote_path.sql")),
    M::up(include_str!("../../migrations/0901_folder_sync_state.sql")),
];
const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATION_LIST);
// ANCHOR_END: migrations

// ANCHOR: migrate
/// Brings the database up to the latest schema and returns its version.
///
/// `rusqlite_migration` records progress in SQLite's `user_version`, so running
/// this on an up-to-date database changes nothing.
///
/// # Errors
///
/// [`StoreError::Migration`] if a migration fails, which rolls it back, or if
/// the file is newer than this build.
pub fn migrate(conn: &mut Connection) -> Result<u32, StoreError> {
    MIGRATIONS.to_latest(conn)?;
    schema_version(conn)
}
// ANCHOR_END: migrate

/// The schema version stored in the file (`PRAGMA user_version`).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the pragma can't be read.
pub fn schema_version(conn: &Connection) -> Result<u32, StoreError> {
    Ok(conn.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_database;

    #[test]
    fn migrations_are_valid() {
        MIGRATIONS.validate().unwrap();
    }

    #[test]
    fn migrate_reaches_the_latest_version() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        assert_eq!(migrate(&mut conn).unwrap(), 10);
        let tables: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name IN ('app_meta', 'settings', 'identities', 'servers')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(tables, 4);
    }

    #[test]
    fn migrate_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(migrate(&mut conn).unwrap(), 10);
    }
}
