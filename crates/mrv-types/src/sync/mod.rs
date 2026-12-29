//! What a server hands the sync engine about messages, protocol-neutral:
//! IMAP fills these in Phase 9, POP3 (Phase 20) and Exchange (Phase 21)
//! later. Nothing here is parsed further than the wire needs.
mod adaptive_size;
mod body_part;
mod fetched_header;
mod progress;
mod select;
mod status;

use crate::MessageFlags;

pub use adaptive_size::AdaptiveSize;
pub use body_part::BodyPart;
pub use fetched_header::{Envelope, EnvelopeAddress, FetchedHeader};
pub use progress::{SyncProgress, SyncStage};
pub use select::{SelectInfo, SelectMode};
pub use status::AccountSyncStatus;

// ANCHOR: flag_update
/// The server-side flags of one message, as a `FETCH (UID FLAGS MODSEQ)`
/// reports them, already mapped to our bits. Keywords the server knows
/// but we have no bit for stay as tag keys.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FlagUpdate {
    pub uid: u32,
    pub flags: MessageFlags,
    pub keywords: Vec<String>,
    /// The message's MODSEQ, when the server has CONDSTORE.
    pub modseq: Option<u64>,
}
// ANCHOR_END: flag_update

/// One MIME part's bytes after transfer decoding, ready for the reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedPart {
    /// The IMAP section, such as `2.1`.
    pub part_id: String,
    pub bytes: Vec<u8>,
}
