//! Mail in the local store: ingest, and from Phase 4.5 threading and live
//! views.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod error;
mod events;
mod ingest;

pub use error::MailboxError;
pub use events::{MailboxEvents, NoEvents};
pub use ingest::{
    HeaderOnlyMessage, IngestBatch, IngestReport, LocationInput, PrepareContext, PreparedMessage,
    RawMessage, prepare_all, prepare_message,
};
