use std::thread::JoinHandle;

use rusqlite::{Connection, Transaction, TransactionBehavior};
use tokio::sync::mpsc;

use super::{QUEUE_CAPACITY, WriteJob, WriterHandle};
use crate::StoreError;

// ANCHOR: spawn_writer
/// Moves `conn` onto a new thread that runs write jobs one at a time, in the
/// order they arrive. The thread ends when every [`WriterHandle`] is dropped,
/// after the jobs already queued have run.
///
/// # Errors
///
/// [`StoreError::Io`] if the thread can't be started.
pub fn spawn_writer(mut conn: Connection) -> Result<(WriterHandle, JoinHandle<()>), StoreError> {
    let (tx, mut rx) = mpsc::channel::<WriteJob>(QUEUE_CAPACITY);
    let thread = std::thread::Builder::new()
        .name("mrv-store-writer".into())
        .spawn(move || {
            while let Some(job) = rx.blocking_recv() {
                job(&mut conn);
            }
            // SQLite suggests this before closing; a failure here loses nothing.
            let _ = conn.execute_batch("PRAGMA optimize;");
        })?;
    Ok((WriterHandle::new(tx), thread))
}
// ANCHOR_END: spawn_writer

// ANCHOR: run_in_transaction
/// Runs `f` inside `BEGIN IMMEDIATE`, which takes the write lock up front, so
/// a reader can never upgrade into a `SQLITE_BUSY` halfway through. `Ok`
/// commits; `Err` drops the transaction, which rolls it back.
pub(crate) fn run_in_transaction<T>(
    conn: &mut Connection,
    f: impl FnOnce(&Transaction<'_>) -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let value = f(&tx)?;
    tx.commit()?;
    Ok(value)
}
// ANCHOR_END: run_in_transaction
