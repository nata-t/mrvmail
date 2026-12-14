//! The writer actor: one thread owns the only write connection (decision 0015).

mod actor;
mod handle;

pub use actor::spawn_writer;
pub use handle::WriterHandle;

/// One unit of work for the writer thread. It gets the connection mutably so
/// it can open a transaction, and reports its own result back to the caller.
pub(crate) type WriteJob = Box<dyn FnOnce(&mut rusqlite::Connection) + Send>;

/// How many jobs may wait before `write` makes the caller wait too.
pub(crate) const QUEUE_CAPACITY: usize = 256;

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
