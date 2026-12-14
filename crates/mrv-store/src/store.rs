use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;

use crate::StoreError;
use crate::db;

/// The open database. For now one connection behind a mutex.
// TODO(phase-4.1.6): replace the mutex with the writer actor and read pool
pub struct Store {
    path: PathBuf,
    conn: Mutex<Connection>,
}

impl Store {
    /// Opens the database at `path`, migrates it to the latest schema and
    /// records the creation metadata on first open.
    ///
    /// # Errors
    ///
    /// Any [`StoreError`] from opening, migrating or writing the metadata.
    pub fn open(path: &Path, core_version: &str) -> Result<Self, StoreError> {
        let mut conn = db::open_database(path)?;
        db::migrate(&mut conn)?;
        db::ensure_created_meta(&conn, core_version)?;
        Ok(Self {
            path: path.to_path_buf(),
            conn: Mutex::new(conn),
        })
    }

    /// The path of the database file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The schema version (`PRAGMA user_version`).
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the pragma can't be read.
    pub fn schema_version(&self) -> Result<u32, StoreError> {
        db::schema_version(&self.conn())
    }

    /// Reads one `app_meta` value, for example `created_at`.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the query fails.
    pub fn meta(&self, key: &str) -> Result<Option<String>, StoreError> {
        db::read_meta(&self.conn(), key)
    }

    /// Runs `f` with the connection. Repositories take a `&Connection`, so
    /// callers reach them through this until the writer actor replaces the
    /// mutex (Phase 4.1.6).
    ///
    /// # Errors
    ///
    /// Whatever `f` returns.
    pub fn with_conn<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        f(&self.conn())
    }

    /// Size of the main database file in bytes. Recent writes can still sit in
    /// the `-wal` file until a checkpoint, so this is a lower bound.
    ///
    /// # Errors
    ///
    /// [`StoreError::Io`] if the file can't be read.
    pub fn file_size_bytes(&self) -> Result<u64, StoreError> {
        Ok(std::fs::metadata(&self.path)?.len())
    }

    /// Runs `PRAGMA optimize`, which SQLite recommends before closing a
    /// connection (Panorama does the same on shutdown).
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the pragma fails.
    pub fn optimize(&self) -> Result<(), StoreError> {
        Ok(self.conn().execute_batch("PRAGMA optimize;")?)
    }

    /// Optimizes, then closes the connection.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if optimizing or closing fails.
    pub fn close(self) -> Result<(), StoreError> {
        let conn = self
            .conn
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        conn.execute_batch("PRAGMA optimize;")?;
        conn.close().map_err(|(_, error)| StoreError::Sqlite(error))
    }

    /// A panic while the lock was held leaves SQLite itself consistent (an
    /// open transaction rolls back), so a poisoned lock is still usable.
    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
