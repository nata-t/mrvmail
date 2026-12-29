//! `* VANISHED [(EARLIER)] <uids>` (RFC 7162 §3.2.10): the UIDs that are
//! gone. With `EARLIER` they vanished before this command, in reply to a
//! QRESYNC `SELECT` or a `FETCH … (VANISHED)`; without it, they were just
//! expunged, replacing `* n EXPUNGE`.
use imap_next::imap_types::response::Data;
use imap_next::imap_types::sequence::{SeqOrUid, Sequence};
use mrv_types::UidSet;

/// One `VANISHED` response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vanished {
    pub uids: UidSet,
    /// `(EARLIER)`: expunged before this command, since our MODSEQ.
    pub earlier: bool,
}

// ANCHOR: parse_vanished
/// The `VANISHED` in `data`, if that is what it is. Single UIDs and ranges
/// both come through; a `*` can't name a known UID and is skipped.
#[must_use]
pub fn parse_vanished(data: &Data<'_>) -> Option<Vanished> {
    let Data::Vanished {
        earlier,
        known_uids,
    } = data
    else {
        return None;
    };
    let mut uids = UidSet::new();
    for sequence in known_uids.0.as_ref() {
        match sequence {
            Sequence::Single(SeqOrUid::Value(uid)) => uids.insert(uid.get()),
            Sequence::Range(SeqOrUid::Value(low), SeqOrUid::Value(high)) => {
                uids.insert_range(low.get(), high.get());
            }
            _ => {}
        }
    }
    Some(Vanished {
        uids,
        earlier: *earlier,
    })
}
// ANCHOR_END: parse_vanished
