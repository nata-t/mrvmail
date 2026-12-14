use mrv_store::StoreError;
use mrv_types::MessageId;
use rusqlite::{Connection, params};

use super::Incoming;
use super::lookup::find_by_rfc_id;

// ANCHOR: adopt_replies
/// Correct threading: messages that reference this one arrived before it,
/// so they were filed under an older ancestor or none. Each whose nearest
/// present reference is now this message gets it as its parent.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn adopt_replies(conn: &Connection, message: &Incoming<'_>) -> Result<(), StoreError> {
    let Some(own) = message.rfc_message_id else {
        return Ok(());
    };
    // A second copy of an ID doesn't adopt; replies belong to the first.
    if find_by_rfc_id(conn, message.account, own, message.id)?.is_some() {
        return Ok(());
    }
    for reply in replies_to(conn, message, own)? {
        let refs = references_of(conn, reply)?;
        let nearest = super::lookup::nearest_present(conn, message.account, &refs, reply)?;
        if nearest == Some(message.id) {
            conn.prepare_cached("UPDATE messages SET thread_parent_id = ?2 WHERE id = ?1")?
                .execute(params![reply.0, message.id.0])?;
        }
    }
    Ok(())
}
// ANCHOR_END: adopt_replies

fn replies_to(
    conn: &Connection,
    message: &Incoming<'_>,
    own: &str,
) -> Result<Vec<MessageId>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT DISTINCT r.message_id FROM message_references r JOIN messages m ON m.id = r.message_id
         WHERE r.ref_rfc_id = ?1 AND m.account_id = ?2 AND m.id != ?3",
    )?;
    let ids = stmt
        .query_map(params![own, message.account.0, message.id.0], |r| r.get(0))?
        .map(|r| r.map(MessageId))
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

fn references_of(conn: &Connection, message: MessageId) -> Result<Vec<String>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT ref_rfc_id FROM message_references WHERE message_id = ?1 ORDER BY position",
    )?;
    let refs = stmt
        .query_map([message.0], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(refs)
}
