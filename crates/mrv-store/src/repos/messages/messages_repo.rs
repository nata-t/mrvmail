use mrv_types::{FolderId, MessageId};
use rusqlite::{Connection, params};

use super::{Location, NewMessage};
use crate::StoreError;

/// Inserts one message row and returns its ID. Locations and references are
/// separate calls, so a caller can batch them in the same transaction.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn insert_message(conn: &Connection, m: &NewMessage) -> Result<MessageId, StoreError> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO messages (account_id, rfc_message_id, thread_id, date, received_at,
           sender, sender_name, recipients, cc_list, bcc_list, reply_to, subject, subject_key,
           size, flags, priority, has_attachments, body_state, blob_hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
    )?;
    stmt.execute(params![
        m.account_id.0,
        m.rfc_message_id,
        m.thread_id.map(|t| t.0),
        m.date,
        m.received_at,
        m.sender,
        m.sender_name,
        m.recipients,
        m.cc_list,
        m.bcc_list,
        m.reply_to,
        m.subject,
        m.subject_key,
        i64::try_from(m.size).unwrap_or(i64::MAX),
        m.flags.bits(),
        m.priority,
        m.has_attachments,
        m.body_state as i64,
        m.blob_hash,
    ])?;
    Ok(MessageId(conn.last_insert_rowid()))
}

/// Records that a message lives in a folder.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails, including a second row for
/// the same folder and message, or a reused UID in the folder.
pub fn insert_location(conn: &Connection, location: &Location) -> Result<(), StoreError> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO message_locations (message_id, folder_id, remote_uid, modseq)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    let modseq = location
        .modseq
        .map(|m| i64::try_from(m).unwrap_or(i64::MAX));
    stmt.execute(params![
        location.message_id.0,
        location.folder_id.0,
        location.remote_uid,
        modseq
    ])?;
    Ok(())
}

/// Stores a message's `References` chain, oldest first, as positions 0, 1, …
///
/// # Errors
///
/// [`StoreError::Sqlite`] if an insert fails.
pub fn insert_references(
    conn: &Connection,
    message_id: MessageId,
    references: &[String],
) -> Result<(), StoreError> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO message_references (message_id, position, ref_rfc_id) VALUES (?1, ?2, ?3)",
    )?;
    for (position, reference) in (0_i64..).zip(references) {
        stmt.execute(params![message_id.0, position, reference])?;
    }
    Ok(())
}

/// The messages in `folder_id` whose raw bytes hash to `blob_hash`. Import
/// uses it to skip a message that is already in the folder.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn message_ids_in_folder_with_blob(
    conn: &Connection,
    folder_id: FolderId,
    blob_hash: &str,
) -> Result<Vec<MessageId>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT m.id FROM messages m
         JOIN message_locations l ON l.message_id = m.id
         WHERE l.folder_id = ?1 AND m.blob_hash = ?2 ORDER BY m.id",
    )?;
    let ids = stmt
        .query_map(params![folder_id.0, blob_hash], |row| row.get(0))?
        .map(|id| id.map(MessageId))
        .collect::<Result<_, _>>()?;
    Ok(ids)
}
