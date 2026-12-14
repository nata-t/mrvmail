use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use crate::blobs::BlobStore;
use crate::read_pool::{READERS, ReadPool, register_locale_collation};
use crate::writer::{WriterHandle, spawn_writer};
use crate::{StoreError, db};

// ANCHOR: store
/// The open database: one writer thread for every write, a pool of read-only
/// connections for queries (decision 0015), and the blob folder beside the
/// database file (decision 0003).
pub struct Store {
    path: PathBuf,
    writer: WriterHandle,
    writer_thread: JoinHandle<()>,
    readers: ReadPool,
    blobs: BlobStore,
}

/// The blob folder's name, next to the database file.
pub const BLOBS_DIR: &str = "blobs";
// ANCHOR_END: store

impl Store {
    // ANCHOR: store_open
    /// Opens the database at `path`, migrates it to the latest schema, records
    /// the creation metadata on first open, then starts the writer thread and
    /// the read pool, and opens `blobs/` beside the file. Migrating happens first, on the caller's thread, so the
    /// readers never see an old schema.
    ///
    /// # Errors
    ///
    /// Any [`StoreError`] from opening, migrating, writing the metadata or
    /// starting the writer.
    pub fn open(path: &Path, core_version: &str) -> Result<Self, StoreError> {
        let mut conn = db::open_database(path)?;
        db::migrate(&mut conn)?;
        db::ensure_created_meta(&conn, core_version)?;
        register_locale_collation(&conn)?;
        let readers = ReadPool::open(path, READERS)?;
        let folder = path.parent().unwrap_or_else(|| Path::new("."));
        let blobs = BlobStore::open_dir(&folder.join(BLOBS_DIR))?;
        let (writer, writer_thread) = spawn_writer(conn)?;
        Ok(Self {
            path: path.to_path_buf(),
            writer,
            writer_thread,
            readers,
            blobs,
        })
    }
    // ANCHOR_END: store_open

    /// The path of the database file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Sends write jobs to the writer thread. Clone it to keep it.
    #[must_use]
    pub fn writer(&self) -> &WriterHandle {
        &self.writer
    }

    /// Runs queries on the read-only connections. Clone it to keep it.
    #[must_use]
    pub fn readers(&self) -> &ReadPool {
        &self.readers
    }

    /// Raw messages by content hash. Clone it to keep it.
    #[must_use]
    pub fn blobs(&self) -> &BlobStore {
        &self.blobs
    }

    /// The schema version (`PRAGMA user_version`).
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the pragma can't be read.
    pub async fn schema_version(&self) -> Result<u32, StoreError> {
        self.readers.read(db::schema_version).await
    }

    /// Reads one `app_meta` value, for example `created_at`.
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the query fails.
    pub async fn meta(&self, key: &str) -> Result<Option<String>, StoreError> {
        let key = key.to_owned();
        self.readers
            .read(move |conn| db::read_meta(conn, &key))
            .await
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

    /// Runs `PRAGMA optimize` on the writer, which SQLite recommends before
    /// closing (Panorama does the same on shutdown).
    ///
    /// # Errors
    ///
    /// [`StoreError::Sqlite`] if the pragma fails.
    pub async fn optimize(&self) -> Result<(), StoreError> {
        self.writer
            .write(|tx| Ok(tx.execute_batch("PRAGMA optimize;")?))
            .await
    }

    // ANCHOR: store_close
    /// Lets the writer finish the jobs already queued, then waits for its
    /// thread to end (it runs `PRAGMA optimize` on the way out). Clones of the
    /// writer handle keep the thread alive, so drop them first.
    ///
    /// # Errors
    ///
    /// [`StoreError::WriterGone`] if the writer thread had panicked.
    pub fn close(self) -> Result<(), StoreError> {
        let Self {
            writer,
            writer_thread,
            readers,
            ..
        } = self;
        drop(readers);
        drop(writer);
        writer_thread.join().map_err(|_| StoreError::WriterGone)
    }
    // ANCHOR_END: store_close
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
