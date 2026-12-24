//! Per-folder key-value data (`folder_properties`, as Panorama keeps it):
//! `imap.subscribed`, `imap.attributes` and whatever later phases add.
use mrv_types::FolderId;
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;

/// Sets one property, replacing an earlier value.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn set_folder_property(
    conn: &Connection,
    folder_id: FolderId,
    name: &str,
    value: &Value,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO folder_properties (folder_id, name, value) VALUES (?1, ?2, ?3)
         ON CONFLICT (folder_id, name) DO UPDATE SET value = excluded.value",
    )?
    .execute(params![folder_id.0, name, value])?;
    Ok(())
}

/// One property, or `None` if it was never set.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn get_folder_property(
    conn: &Connection,
    folder_id: FolderId,
    name: &str,
) -> Result<Option<Value>, StoreError> {
    let value = conn
        .prepare_cached("SELECT value FROM folder_properties WHERE folder_id = ?1 AND name = ?2")?
        .query_row(params![folder_id.0, name], |row| row.get(0))
        .optional()?;
    Ok(value)
}
