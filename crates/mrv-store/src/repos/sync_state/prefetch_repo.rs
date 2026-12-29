//! The messages a folder still has only headers for, as the prefetch job
//! picks from them.
use mrv_types::{FolderId, MessageFlags, MessageId};
use rusqlite::Connection;

use crate::StoreError;

/// One header-only message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderOnlyRow {
    pub message: MessageId,
    pub uid: u32,
    /// Unix seconds.
    pub date: i64,
    pub size: u64,
    pub flags: MessageFlags,
}

/// Every message of the folder with `body_state = 1` and no blob.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn headers_without_body(
    conn: &Connection,
    folder_id: FolderId,
) -> Result<Vec<HeaderOnlyRow>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT m.id, l.remote_uid, m.date, m.size, m.flags FROM messages m
         JOIN message_locations l ON l.message_id = m.id
         WHERE l.folder_id = ?1 AND l.remote_uid IS NOT NULL
           AND m.body_state = 1 AND m.blob_hash IS NULL
         ORDER BY l.remote_uid DESC",
    )?;
    let rows = stmt.query_map([folder_id.0], |row| {
        Ok(HeaderOnlyRow {
            message: MessageId(row.get(0)?),
            uid: row.get(1)?,
            date: row.get(2)?,
            size: u64::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
            flags: MessageFlags::from_bits_retain(row.get(4)?),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
