//! Opening a folder for message sync. The mode says how much the server
//! can tell us in the `SELECT` itself (RFC 7162 §3.2.5).
use super::FlagUpdate;
use crate::UidSet;

// ANCHOR: select_mode
/// How to open the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectMode {
    /// A bare `SELECT`.
    Plain,
    /// `SELECT … (CONDSTORE)`: ask for `HIGHESTMODSEQ`.
    Condstore,
    /// `SELECT … (QRESYNC (uidvalidity modseq known-uids))`: ask for every
    /// expunge and flag change since `modseq` in the reply.
    Qresync {
        uid_validity: u32,
        modseq: u64,
        known_uids: UidSet,
    },
}
// ANCHOR_END: select_mode

// ANCHOR: select_info
/// What the `SELECT` reported.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectInfo {
    pub uid_validity: u32,
    /// `None` when the server left `[UIDNEXT]` out; the caller keeps its
    /// stored value (`nsImapMailFolder::UpdateImapMailboxInfo`).
    pub uid_next: Option<u32>,
    /// `None` without CONDSTORE, or after `[NOMODSEQ]` (RFC 7162 §3.1.2).
    pub highest_modseq: Option<u64>,
    /// The server said `[NOMODSEQ]`: this folder keeps no MODSEQ, so the
    /// plain path is the only one that works for it.
    pub no_modseq: bool,
    pub exists: u32,
    /// UIDs expunged since our MODSEQ (`VANISHED (EARLIER)`), QRESYNC only.
    pub vanished: UidSet,
    /// Flags changed since our MODSEQ, QRESYNC only.
    pub changed: Vec<FlagUpdate>,
}
// ANCHOR_END: select_info
