//! `SELECT <mailbox> (QRESYNC (<uidvalidity> <modseq> <known-uids>))`
//! (RFC 7162 §3.2.5): the server answers with `VANISHED (EARLIER)` for the
//! expunged UIDs and a `FETCH (UID FLAGS MODSEQ)` for every changed one.
use imap_next::imap_types::response::Data;
use mrv_types::{FlagUpdate, SelectInfo, SelectMode, UidSet};

use super::vanished::parse_vanished;
use crate::connection::Completed;
use crate::messages::fetched_header;
use crate::{CapabilityFlags, ImapConnection, ImapError};

/// Where the folder stood after the last sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QresyncParams {
    pub uid_validity: u32,
    pub modseq: u64,
    /// The UIDs we have, so the server can leave out vanished UIDs we never
    /// knew (§3.2.5.1); empty means "tell me everything".
    pub known_uids: UidSet,
}

// ANCHOR: select_qresync
/// Opens the mailbox with QRESYNC and collects `HIGHESTMODSEQ`,
/// `VANISHED (EARLIER)` and the flag `FETCH`es into the [`SelectInfo`].
/// The session must have `ENABLE`d QRESYNC (§3.2.3), which the setup does
/// when the server announces it. A `[NOMODSEQ]` reply (§3.1.2) comes back
/// as `no_modseq`, for the caller to mark the folder for the plain path.
///
/// # Errors
///
/// [`ImapError::Protocol`] when QRESYNC was never enabled; otherwise as
/// [`crate::select_mailbox`].
pub async fn select_qresync(
    conn: &mut ImapConnection,
    mailbox: &str,
    params: QresyncParams,
) -> Result<SelectInfo, ImapError> {
    if !conn.capabilities().has(CapabilityFlags::QRESYNC) {
        return Err(ImapError::protocol(
            "QRESYNC is not enabled on this session",
        ));
    }
    let mode = SelectMode::Qresync {
        uid_validity: params.uid_validity,
        modseq: params.modseq,
        known_uids: params.known_uids,
    };
    crate::select_mailbox(conn, mailbox, &mode).await
}
// ANCHOR_END: select_qresync

/// The QRESYNC half of a `SELECT` reply: vanished UIDs and changed flags.
/// Harmless on a plain `SELECT`, which has neither.
pub(crate) fn resync_results(completed: &Completed, info: &mut SelectInfo) {
    for data in &completed.data {
        if let Some(vanished) = parse_vanished(data) {
            info.vanished = info.vanished.union(&vanished.uids);
            continue;
        }
        let Data::Fetch { items, .. } = data else {
            continue;
        };
        let Some(header) = fetched_header(items.as_ref()) else {
            continue;
        };
        info.changed.push(FlagUpdate {
            uid: header.uid,
            flags: header.flags,
            keywords: header.keywords,
            modseq: header.modseq,
        });
    }
}
