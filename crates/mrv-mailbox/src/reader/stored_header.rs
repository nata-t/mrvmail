//! The header a message shows before its body is downloaded: what the sync
//! stored from the server's envelope (subject, sender, date). Parsing the
//! raw message replaces it once the body arrives (9.7).
use mrv_types::{EmailAddress, HeaderView, MessageId};
use rusqlite::Connection;

// ANCHOR: stored_header
/// The stored subject, sender and date (Unix ms) of message `id`.
///
/// # Errors
///
/// [`mrv_store::StoreError::Sqlite`] if the row can't be read.
pub(super) fn stored_header(
    conn: &Connection,
    id: MessageId,
    date_ms: i64,
) -> Result<HeaderView, mrv_store::StoreError> {
    let (subject, sender, name): (Option<String>, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT subject, sender, sender_name FROM messages WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
    // `sender` holds the whole `From`: "Ann <ann@example.org>".
    let from = sender
        .map(|from| EmailAddress {
            name: name.filter(|n| !n.is_empty()),
            address: crate::address_of(&from).unwrap_or(from),
        })
        .into_iter()
        .collect();
    Ok(HeaderView {
        subject,
        from,
        date: date_ms,
        ..HeaderView::default()
    })
}
// ANCHOR_END: stored_header
