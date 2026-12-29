//! The start of each message's body for the list snippet: Thunderbird's
//! `kBodyStart` fetch (`nsImapProtocol::FetchMessage`), the `Content-Type`
//! and `Content-Transfer-Encoding` headers plus the first bytes of `TEXT`,
//! which together parse as a small message of their own.
use imap_next::imap_types::fetch::{MessageDataItem, Section};
use imap_next::imap_types::response::Data;
use mrv_types::UidSet;

use crate::{ImapConnection, ImapError};

/// One message's preview: the two headers, the blank line, then the first
/// `bytes` of the body as sent (still transfer-encoded).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub uid: u32,
    pub raw: Vec<u8>,
}

// ANCHOR: fetch_previews
/// `UID FETCH <uids> (UID BODY.PEEK[HEADER.FIELDS (CONTENT-TYPE
/// CONTENT-TRANSFER-ENCODING)] BODY.PEEK[TEXT]<0.bytes>)` for a whole
/// batch in one command. Messages the server didn't report are absent.
///
/// # Errors
///
/// [`ImapError::No`] or [`ImapError::Bad`] when the server refuses;
/// connection errors as they happen.
pub async fn fetch_previews(
    conn: &mut ImapConnection,
    uids: &UidSet,
    bytes: u32,
) -> Result<Vec<Preview>, ImapError> {
    if uids.is_empty() {
        return Ok(Vec::new());
    }
    let command = format!(
        "UID FETCH {uids} (UID BODY.PEEK[HEADER.FIELDS (CONTENT-TYPE \
         CONTENT-TRANSFER-ENCODING)] BODY.PEEK[TEXT]<0.{bytes}>)"
    );
    let completed = conn.execute_raw(&command).await?.into_ok()?;
    Ok(completed
        .data
        .iter()
        .filter_map(|data| match data {
            Data::Fetch { items, .. } => preview(items.as_ref()),
            _ => None,
        })
        .filter(|preview| uids.contains(preview.uid))
        .collect())
}
// ANCHOR_END: fetch_previews

fn preview(items: &[MessageDataItem<'_>]) -> Option<Preview> {
    let mut uid = 0;
    let (mut head, mut text) = (Vec::new(), Vec::new());
    for item in items {
        match item {
            MessageDataItem::Uid(value) => uid = value.get(),
            MessageDataItem::BodyExt {
                section: Some(Section::HeaderFields(None, _)),
                data,
                ..
            } => head = data.0.as_ref().map_or_default(|d| d.as_ref().to_vec()),
            MessageDataItem::BodyExt {
                section: Some(Section::Text(None)),
                data,
                ..
            } => text = data.0.as_ref().map_or_default(|d| d.as_ref().to_vec()),
            _ => {}
        }
    }
    if uid == 0 {
        return None;
    }
    let mut raw = head;
    if !raw.ends_with(b"\r\n\r\n") {
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(&text);
    Some(Preview { uid, raw })
}
