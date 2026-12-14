//! Turning raw messages into rows: prepare in parallel, commit in batches.

mod commit;
mod ingest_batch;
mod prepare;
mod prepared;
mod sender_name;

pub use ingest_batch::{IngestBatch, IngestReport};
pub use prepare::{prepare_all, prepare_message};
pub use prepared::{HeaderOnlyMessage, LocationInput, PrepareContext, PreparedMessage, RawMessage};
pub(crate) use sender_name::bare_address;
