//! Flags of known messages: all of them (the plain scan of
//! `nsImapProtocol::ProcessMailboxUpdate`) or only those changed since a
//! MODSEQ (`UID FETCH … (FLAGS) (CHANGEDSINCE m)`, RFC 7162 §3.1.4).
use imap_next::imap_types::response::Data;
use mrv_types::{FlagUpdate, UidSet};

use super::fetched_item::fetched_header;
use crate::{ImapConnection, ImapError};

// ANCHOR: fetch_flags
/// The flags of `uids`, or with `changed_since`, only of those whose
/// MODSEQ is above it. Messages the server didn't report are absent.
///
/// # Errors
///
/// [`ImapError::Bad`] when the server rejects `CHANGEDSINCE` (the caller
/// marks the folder `imap.condstore_broken`); [`ImapError::No`] and
/// connection errors as they happen.
pub async fn fetch_flags(
    conn: &mut ImapConnection,
    uids: &UidSet,
    changed_since: Option<u64>,
) -> Result<Vec<FlagUpdate>, ImapError> {
    if uids.is_empty() {
        return Ok(Vec::new());
    }
    let command = match changed_since {
        Some(modseq) => format!("UID FETCH {uids} (UID FLAGS MODSEQ) (CHANGEDSINCE {modseq})"),
        None => format!("UID FETCH {uids} (UID FLAGS)"),
    };
    let completed = conn.execute_raw(&command).await?.into_ok()?;
    Ok(completed
        .data
        .iter()
        .filter_map(|data| match data {
            Data::Fetch { items, .. } => fetched_header(items.as_ref()),
            _ => None,
        })
        .filter(|header| uids.contains(header.uid))
        .map(|header| FlagUpdate {
            uid: header.uid,
            flags: header.flags,
            keywords: header.keywords,
            modseq: header.modseq,
        })
        .collect())
}
// ANCHOR_END: fetch_flags
