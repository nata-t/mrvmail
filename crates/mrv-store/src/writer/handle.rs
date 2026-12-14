use rusqlite::Transaction;
use tokio::sync::{mpsc, oneshot};

use super::WriteJob;
use super::actor::run_in_transaction;
use crate::StoreError;

/// A cheap, cloneable way to send work to the writer thread.
#[derive(Clone)]
pub struct WriterHandle {
    jobs: mpsc::Sender<WriteJob>,
}

impl WriterHandle {
    pub(crate) fn new(jobs: mpsc::Sender<WriteJob>) -> Self {
        Self { jobs }
    }

    // ANCHOR: write
    /// Runs `f` on the writer thread in its own `BEGIN IMMEDIATE` transaction
    /// and returns its result. Jobs run in the order they were queued. When
    /// 256 jobs are already waiting, this waits for room first.
    ///
    /// # Errors
    ///
    /// Whatever `f` returns (the transaction is rolled back), a
    /// [`StoreError::Sqlite`] from beginning or committing, or
    /// [`StoreError::WriterGone`] if the writer thread has stopped.
    pub async fn write<T, F>(&self, f: F) -> Result<T, StoreError>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> Result<T, StoreError> + Send + 'static,
    {
        let (reply, answer) = oneshot::channel();
        let job: WriteJob = Box::new(move |conn| {
            // The caller may have stopped waiting; the write still happened.
            let _ = reply.send(run_in_transaction(conn, f));
        });
        self.jobs
            .send(job)
            .await
            .map_err(|_| StoreError::WriterGone)?;
        answer.await.map_err(|_| StoreError::WriterGone)?
    }
    // ANCHOR_END: write
}
