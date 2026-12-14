use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::Connection;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::collation::register_locale_collation;
use crate::{StoreError, open_database};

/// How many read connections the pool keeps open.
pub const READERS: usize = 4;

/// A fixed set of read-only connections. Each `read` borrows one for the
/// length of its closure; a fifth concurrent reader waits for a free one.
#[derive(Clone)]
pub struct ReadPool {
    inner: Arc<Inner>,
}

struct Inner {
    idle: Mutex<Vec<Connection>>,
    permits: Arc<Semaphore>,
}

impl ReadPool {
    // ANCHOR: open
    /// Opens `size` connections to an already migrated database, each with
    /// `PRAGMA query_only=ON`, the `locale` collation and the `rarray` table
    /// function.
    ///
    /// # Errors
    ///
    /// Any [`StoreError`] from opening a connection or setting it up.
    pub fn open(path: &Path, size: usize) -> Result<Self, StoreError> {
        let mut idle = Vec::with_capacity(size);
        for _ in 0..size {
            let conn = open_database(path)?;
            conn.execute_batch("PRAGMA query_only = ON;")?;
            register_locale_collation(&conn)?;
            // `rarray(?)` lets a live view fetch a window's rows in one query.
            rusqlite::vtab::array::load_module(&conn)?;
            idle.push(conn);
        }
        let inner = Inner {
            idle: Mutex::new(idle),
            permits: Arc::new(Semaphore::new(size)),
        };
        Ok(Self {
            inner: Arc::new(inner),
        })
    }
    // ANCHOR_END: open

    // ANCHOR: read
    /// Runs `f` with a free connection on tokio's blocking pool, so a slow
    /// query never holds up an async task.
    ///
    /// # Errors
    ///
    /// Whatever `f` returns, or [`StoreError::ReaderGone`] if `f` panicked.
    /// The connection goes back to the pool either way.
    pub async fn read<T, F>(&self, f: F) -> Result<T, StoreError>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, StoreError> + Send + 'static,
    {
        let permit = Arc::clone(&self.inner.permits)
            .acquire_owned()
            .await
            .map_err(|_| StoreError::ReaderGone)?;
        let inner = Arc::clone(&self.inner);
        tokio::task::spawn_blocking(move || inner.run(f, permit))
            .await
            .map_err(|_| StoreError::ReaderGone)?
    }
    // ANCHOR_END: read
}

impl Inner {
    /// Borrows a connection for `f` and always returns it, even when `f`
    /// panics (tests unwind; release builds abort), before freeing the permit.
    fn run<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, StoreError>,
        permit: OwnedSemaphorePermit,
    ) -> Result<T, StoreError> {
        let conn = self.idle().pop().ok_or(StoreError::ReaderGone)?;
        let result = std::panic::catch_unwind(AssertUnwindSafe(|| f(&conn)));
        self.idle().push(conn);
        drop(permit);
        result.map_err(|_| StoreError::ReaderGone)?
    }

    /// The idle list is only pushed and popped, so a poisoned lock is safe.
    fn idle(&self) -> std::sync::MutexGuard<'_, Vec<Connection>> {
        self.idle.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
