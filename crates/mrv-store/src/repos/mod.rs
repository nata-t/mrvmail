pub mod accounts;
pub mod attachments;
pub mod folders;
pub mod messages;
pub mod remote_content;
pub mod settings;
pub mod sync_state;
pub mod tags;
pub mod threads;

/// A migrated database in a temporary directory, for repository tests.
#[cfg(test)]
pub(crate) fn test_db() -> (tempfile::TempDir, rusqlite::Connection) {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = crate::open_database(&dir.path().join("db.sqlite")).unwrap();
    crate::db::migrate(&mut conn).unwrap();
    (dir, conn)
}
