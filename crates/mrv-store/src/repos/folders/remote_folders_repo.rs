//! The `folders` rows of a synced account, with the server-side columns the
//! reconcile (`mrv-sync`, 8.6) reads and writes.
use mrv_types::{AccountId, FolderFlags, FolderId};
use rusqlite::types::Value;
use rusqlite::{Connection, Row, params};

use super::folder_properties_repo::set_folder_property;
use crate::StoreError;

/// The property that records a folder's IMAP subscription (0 or 1).
pub const SUBSCRIBED_PROPERTY: &str = "imap.subscribed";

/// One folder as the reconcile sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFolderRow {
    pub id: FolderId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    /// `None` for a folder that exists only locally.
    pub remote_path: Option<String>,
    pub delimiter: Option<char>,
    pub flags: FolderFlags,
    pub sort_order: Option<i64>,
    pub subscribed: bool,
    pub total_count: u32,
    pub unread_count: u32,
}

/// A server folder to add.
#[derive(Debug, Clone)]
pub struct NewRemoteFolder<'a> {
    pub account_id: AccountId,
    pub parent_id: Option<FolderId>,
    pub name: &'a str,
    pub remote_path: &'a str,
    pub delimiter: Option<char>,
    pub flags: FolderFlags,
    pub subscribed: bool,
}

/// What a listing changed about a folder we already have.
#[derive(Debug, Clone)]
pub struct RemoteFolderPatch<'a> {
    pub parent_id: Option<FolderId>,
    pub name: &'a str,
    pub delimiter: Option<char>,
    pub flags: FolderFlags,
    pub subscribed: bool,
}

const COLUMNS: &str =
    "f.id, f.parent_id, f.name, f.remote_path, f.delimiter, f.flags, f.sort_order,
    (SELECT value FROM folder_properties p WHERE p.folder_id = f.id AND p.name = 'imap.subscribed'),
    f.total_count, f.unread_count";

/// Every folder of `account`, local-only ones included, by id.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn list_remote_folders(
    conn: &Connection,
    account_id: AccountId,
) -> Result<Vec<RemoteFolderRow>, StoreError> {
    let sql = format!("SELECT {COLUMNS} FROM folders f WHERE f.account_id = ?1 ORDER BY f.id");
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map([account_id.0], row_from)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn row_from(row: &Row<'_>) -> rusqlite::Result<RemoteFolderRow> {
    let delimiter: Option<String> = row.get(4)?;
    let subscribed: Option<i64> = row.get(7)?;
    Ok(RemoteFolderRow {
        id: FolderId(row.get(0)?),
        parent_id: row.get::<_, Option<i64>>(1)?.map(FolderId),
        name: row.get(2)?,
        remote_path: row.get(3)?,
        delimiter: delimiter.and_then(|d| d.chars().next()),
        flags: FolderFlags::from_bits_retain(row.get(5)?),
        sort_order: row.get(6)?,
        subscribed: subscribed.unwrap_or(0) != 0,
        total_count: row.get(8)?,
        unread_count: row.get(9)?,
    })
}

/// Adds a server folder and returns its id. Its sort order is set later,
/// once every sibling is known.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails, for example for a second
/// folder with the same `remote_path`.
pub fn insert_remote_folder(
    conn: &Connection,
    folder: &NewRemoteFolder<'_>,
) -> Result<FolderId, StoreError> {
    conn.prepare_cached(
        "INSERT INTO folders (account_id, parent_id, name, remote_path, delimiter, flags)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?
    .execute(params![
        folder.account_id.0,
        folder.parent_id.map(|id| id.0),
        folder.name,
        folder.remote_path,
        folder.delimiter.map(String::from),
        folder.flags.bits(),
    ])?;
    let id = FolderId(conn.last_insert_rowid());
    set_subscribed(conn, id, folder.subscribed)?;
    Ok(id)
}

/// Writes what the server now says about an existing folder.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn update_remote_folder(
    conn: &Connection,
    id: FolderId,
    patch: &RemoteFolderPatch<'_>,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "UPDATE folders SET parent_id = ?2, name = ?3, delimiter = ?4, flags = ?5 WHERE id = ?1",
    )?
    .execute(params![
        id.0,
        patch.parent_id.map(|id| id.0),
        patch.name,
        patch.delimiter.map(String::from),
        patch.flags.bits(),
    ])?;
    set_subscribed(conn, id, patch.subscribed)
}

fn set_subscribed(conn: &Connection, id: FolderId, subscribed: bool) -> Result<(), StoreError> {
    set_folder_property(
        conn,
        id,
        SUBSCRIBED_PROPERTY,
        &Value::Integer(subscribed.into()),
    )
}

/// Removes a folder; its subfolders, messages and properties go with it
/// (`ON DELETE CASCADE`). Returns whether a row was removed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails.
pub fn delete_folder(conn: &Connection, id: FolderId) -> Result<bool, StoreError> {
    let removed = conn
        .prepare_cached("DELETE FROM folders WHERE id = ?1")?
        .execute([id.0])?;
    Ok(removed > 0)
}

/// Sets where a folder sorts among its siblings.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_folder_sort_order(
    conn: &Connection,
    id: FolderId,
    sort_order: Option<i64>,
) -> Result<(), StoreError> {
    conn.prepare_cached("UPDATE folders SET sort_order = ?2 WHERE id = ?1")?
        .execute(params![id.0, sort_order])?;
    Ok(())
}
