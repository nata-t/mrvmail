//! Turning raw messages into rows: prepare in parallel, commit in batches.

mod backfill;
mod body_summary;
mod commit;
mod ingest_batch;
mod prepare;
mod prepared;
mod sender_name;

pub use backfill::{BODY_SUMMARY_JOB, BodySummaryJob};
pub use body_summary::{SNIPPET_CHARS, body_summary, snippet_of};
pub use ingest_batch::{IngestBatch, IngestReport};
pub use prepare::{prepare_all, prepare_message};
pub use prepared::{HeaderOnlyMessage, LocationInput, PrepareContext, PreparedMessage, RawMessage};
pub(crate) use sender_name::bare_address;
