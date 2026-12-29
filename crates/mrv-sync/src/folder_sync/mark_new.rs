//! The `New` flag (10.4.2): "arrived since the folder was last opened"
//! (`nsMsgMessageFlags::New`). Mail that an incremental sync fetches, after
//! IDLE, NOTIFY or a poll said something changed, is new; mail the first
//! sync of a folder fills in is not, nor is imported mail. Notifications
//! (10.4.3) start from this flag.
use mrv_mailbox::PreparedMessage;
use mrv_types::MessageFlags;

/// Why a batch of messages is being fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrival {
    /// The folder's first sync, or a refill after a new UIDVALIDITY.
    Backfill,
    /// Messages that came in since the last sync.
    New,
}

// ANCHOR: mark_new
/// Sets `New` on a message an incremental sync fetched.
pub(crate) fn mark_new(prepared: &mut PreparedMessage, arrival: Arrival) {
    if arrival == Arrival::New {
        prepared.flags |= MessageFlags::NEW;
    }
}
// ANCHOR_END: mark_new
