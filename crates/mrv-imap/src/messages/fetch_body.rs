//! A whole message in chunks (`nsImapProtocol::FetchTryChunking`): one
//! `UID FETCH <uid> (BODY.PEEK[]<offset.size>)` after another, the size
//! learned from how long each took, until a chunk comes back shorter than
//! asked. `RFC822.SIZE` is never trusted to say where the end is
//! (`test_imapChunks.js`).
use std::time::Instant;

use imap_next::imap_types::fetch::MessageDataItem;
use imap_next::imap_types::response::Data;
use mrv_types::AdaptiveSize;

use crate::{ImapConnection, ImapError};

// ANCHOR: fetch_message
/// The raw message, read in chunks of `sizes.current` bytes. With `limit`,
/// at most that many bytes (a partial body, 9.7.3). A connection that
/// drops mid-literal fails the whole fetch; nothing is kept
/// (`test_imapTruncatedOfflineBody.js`).
///
/// # Errors
///
/// [`ImapError::Protocol`] when the server has no such message;
/// [`ImapError::No`], [`ImapError::Bad`] and connection errors as they
/// happen.
pub async fn fetch_message(
    conn: &mut ImapConnection,
    uid: u32,
    sizes: &mut AdaptiveSize,
    limit: Option<u64>,
) -> Result<Vec<u8>, ImapError> {
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        let room = limit.map_or(u64::MAX, |limit| limit.saturating_sub(bytes.len() as u64));
        let ask = sizes.current.min(room).max(1);
        let started = Instant::now();
        let Some(chunk) = fetch_chunk(conn, uid, bytes.len() as u64, ask).await? else {
            if bytes.is_empty() {
                return Err(ImapError::protocol(format!("no message with UID {uid}")));
            }
            break;
        };
        sizes.record(started.elapsed(), chunk.len() as u64);
        let short = (chunk.len() as u64) < ask;
        bytes.extend_from_slice(&chunk);
        if short || limit.is_some_and(|limit| bytes.len() as u64 >= limit) {
            break;
        }
    }
    Ok(bytes)
}
// ANCHOR_END: fetch_message

/// One `BODY.PEEK[]<offset.size>`; `None` when the server reported no
/// such message (expunged meanwhile).
async fn fetch_chunk(
    conn: &mut ImapConnection,
    uid: u32,
    offset: u64,
    size: u64,
) -> Result<Option<Vec<u8>>, ImapError> {
    let command = format!("UID FETCH {uid} (BODY.PEEK[]<{offset}.{size}>)");
    let completed = conn.execute_raw(&command).await?.into_ok()?;
    for data in &completed.data {
        let Data::Fetch { items, .. } = data else {
            continue;
        };
        let ours = items
            .as_ref()
            .iter()
            .any(|item| matches!(item, MessageDataItem::Uid(found) if found.get() == uid));
        if !ours {
            continue;
        }
        let body = items.as_ref().iter().find_map(|item| match item {
            MessageDataItem::BodyExt {
                section: None,
                data,
                ..
            } => Some(data.0.as_ref().map_or_default(|d| d.as_ref().to_vec())),
            _ => None,
        });
        if let Some(body) = body {
            return Ok(Some(body));
        }
    }
    Ok(None)
}
