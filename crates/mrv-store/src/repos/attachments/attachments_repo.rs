use mrv_types::MessageId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;

/// One `attachments` row, before it has an ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAttachment {
    /// The jsmime part number, such as `1.2` or `2$.1`.
    pub part_id: String,
    pub filename: Option<String>,
    pub mime_type: String,
    pub size: Option<u64>,
    pub content_id: Option<String>,
    /// Shown inside the body through a `cid:` URL.
    pub is_inline: bool,
}

/// A stored attachment: its row ID and fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAttachment {
    pub id: i64,
    pub message_id: MessageId,
    pub fields: NewAttachment,
}

/// What reading a message's body yields for its row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BodySummaryRow {
    /// The start of the body text; empty when there is none.
    pub snippet: String,
    pub has_attachments: bool,
    pub attachments: Vec<NewAttachment>,
}

// ANCHOR: save_body_summary
/// Writes a message's snippet, `has_attachments` and attachment rows,
/// replacing any earlier ones, so running it twice is harmless.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a write fails.
pub fn save_body_summary(
    conn: &Connection,
    message: MessageId,
    summary: &BodySummaryRow,
) -> Result<(), StoreError> {
    conn.prepare_cached("UPDATE messages SET snippet = ?2, has_attachments = ?3 WHERE id = ?1")?
        .execute(params![message.0, summary.snippet, summary.has_attachments])?;
    conn.prepare_cached("DELETE FROM attachments WHERE message_id = ?1")?
        .execute([message.0])?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO attachments (message_id, part_id, filename, mime_type, size, content_id, is_inline)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for a in &summary.attachments {
        let size = a.size.map(|s| i64::try_from(s).unwrap_or(i64::MAX));
        insert.execute(params![
            message.0,
            a.part_id,
            a.filename,
            a.mime_type,
            size,
            a.content_id,
            a.is_inline
        ])?;
    }
    Ok(())
}
// ANCHOR_END: save_body_summary

/// A message's attachments, inline ones included, in part order.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn attachments_of(
    conn: &Connection,
    message: MessageId,
) -> Result<Vec<StoredAttachment>, StoreError> {
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM attachments WHERE message_id = ?1 ORDER BY id"
    ))?;
    let rows = stmt.query_map([message.0], stored_attachment)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// One attachment by its row ID, if it exists.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn attachment_by_id(
    conn: &Connection,
    id: i64,
) -> Result<Option<StoredAttachment>, StoreError> {
    Ok(conn
        .prepare_cached(&format!("SELECT {COLUMNS} FROM attachments WHERE id = ?1"))?
        .query_row([id], stored_attachment)
        .optional()?)
}

const COLUMNS: &str = "id, message_id, part_id, filename, mime_type, size, content_id, is_inline";

fn stored_attachment(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredAttachment> {
    Ok(StoredAttachment {
        id: row.get(0)?,
        message_id: MessageId(row.get(1)?),
        fields: NewAttachment {
            part_id: row.get(2)?,
            filename: row.get(3)?,
            mime_type: row.get(4)?,
            size: row
                .get::<_, Option<i64>>(5)?
                .map(|s| u64::try_from(s).unwrap_or(0)),
            content_id: row.get(6)?,
            is_inline: row.get(7)?,
        },
    })
}

/// Up to `limit` messages whose body is stored but whose snippet hasn't
/// been computed yet, with their blob hashes, lowest ID first.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn messages_missing_snippet(
    conn: &Connection,
    limit: usize,
) -> Result<Vec<(MessageId, String)>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, blob_hash FROM messages
         WHERE snippet IS NULL AND body_state = 3 AND blob_hash IS NOT NULL
         ORDER BY id LIMIT ?1",
    )?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = stmt.query_map([limit], |row| Ok((MessageId(row.get(0)?), row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// How many messages [`messages_missing_snippet`] would still return.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn count_missing_snippets(conn: &Connection) -> Result<u64, StoreError> {
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM messages
         WHERE snippet IS NULL AND body_state = 3 AND blob_hash IS NOT NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(u64::try_from(count).unwrap_or(0))
}

/// Sets only the snippet, for a message whose body isn't stored yet: the
/// attachment rows and `has_attachments` (from `BODYSTRUCTURE`) stay.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_snippet(conn: &Connection, message: MessageId, snippet: &str) -> Result<(), StoreError> {
    conn.prepare_cached("UPDATE messages SET snippet = ?2 WHERE id = ?1")?
        .execute(params![message.0, snippet])?;
    Ok(())
}

#[cfg(test)]
#[path = "attachments_tests.rs"]
mod tests;
