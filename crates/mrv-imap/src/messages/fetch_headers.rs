//! The header fetch of the first sync (`nsImapProtocol::FolderHeaderDump`,
//! `FolderMsgDumpLoop`): one `UID FETCH` per batch, the fields the database
//! needs, nothing from the body.
use futures_util::stream::{self, Stream, StreamExt};
use imap_next::imap_types::response::Data;
use mrv_types::{FetchedHeader, UidSet};

use super::fetched_item::fetched_header;
use crate::{ImapConnection, ImapError};

// ANCHOR: header_fields
/// The header fields fetched next to `ENVELOPE`: Thunderbird's
/// `IMAP_DB_HEADERS` without `Newsgroups` and `Received` (the date fallback
/// is `INTERNALDATE`), plus the list headers Views need (Phase 12).
pub const HEADER_FIELDS: &str =
    "REFERENCES IN-REPLY-TO REPLY-TO PRIORITY X-PRIORITY CONTENT-TYPE LIST-ID LIST-UNSUBSCRIBE";
// ANCHOR_END: header_fields

/// The command for one batch. `with_modseq` adds `MODSEQ`, which only a
/// CONDSTORE server accepts.
fn command(uids: &UidSet, with_modseq: bool) -> String {
    let modseq = if with_modseq { " MODSEQ" } else { "" };
    format!(
        "UID FETCH {uids} (UID FLAGS INTERNALDATE RFC822.SIZE ENVELOPE BODYSTRUCTURE \
         BODY.PEEK[HEADER.FIELDS ({HEADER_FIELDS})]{modseq})"
    )
}

// ANCHOR: fetch_headers
/// Fetches the headers of `uids` in the selected mailbox. The stream yields
/// one item per message the server reported; a `FETCH` for a message
/// outside `uids` (an unsolicited flag change, say) is ignored, and a
/// failed command ends the stream with its error.
pub fn fetch_headers<'a>(
    conn: &'a mut ImapConnection,
    uids: &UidSet,
    with_modseq: bool,
) -> impl Stream<Item = Result<FetchedHeader, ImapError>> + 'a {
    let uids = uids.clone();
    stream::once(async move { run(conn, &uids, with_modseq).await })
        .map(|result| match result {
            Ok(headers) => stream::iter(headers.into_iter().map(Ok).collect::<Vec<_>>()),
            Err(error) => stream::iter(vec![Err(error)]),
        })
        .flatten()
}
// ANCHOR_END: fetch_headers

async fn run(
    conn: &mut ImapConnection,
    uids: &UidSet,
    with_modseq: bool,
) -> Result<Vec<FetchedHeader>, ImapError> {
    if uids.is_empty() {
        return Ok(Vec::new());
    }
    let completed = conn
        .execute_raw(&command(uids, with_modseq))
        .await?
        .into_ok()?;
    Ok(collect(&completed.data, uids))
}

/// The headers in `data` that belong to `uids`, in the server's order.
pub(crate) fn collect(data: &[Data<'_>], uids: &UidSet) -> Vec<FetchedHeader> {
    data.iter()
        .filter_map(|item| match item {
            Data::Fetch { items, .. } => fetched_header(items.as_ref()),
            _ => None,
        })
        .filter(|header| uids.contains(header.uid))
        .collect()
}
