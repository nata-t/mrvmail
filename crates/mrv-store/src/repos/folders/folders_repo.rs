use mrv_types::{AccountId, FolderFlags, FolderId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;

/// The fields needed to create a folder.
#[derive(Debug, Clone)]
pub struct NewFolder<'a> {
    pub account_id: AccountId,
    /// `None` for a folder at the top of the account.
    pub parent_id: Option<FolderId>,
    pub name: &'a str,
    pub flags: FolderFlags,
    /// Lower sorts first; `None` sorts after every numbered folder, by name.
    pub sort_order: Option<i64>,
}

/// Creates a folder and returns its ID.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails, including when the parent
/// already has a child with this name.
pub fn insert_folder(conn: &Connection, folder: &NewFolder<'_>) -> Result<FolderId, StoreError> {
    conn.execute(
        "INSERT INTO folders (account_id, parent_id, name, flags, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            folder.account_id.0,
            folder.parent_id.map(|id| id.0),
            folder.name,
            folder.flags.bits(),
            folder.sort_order
        ],
    )?;
    Ok(FolderId(conn.last_insert_rowid()))
}

/// The folder with this name under `parent_id` (`None` for the top level).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn find_folder(
    conn: &Connection,
    account_id: AccountId,
    parent_id: Option<FolderId>,
    name: &str,
) -> Result<Option<FolderId>, StoreError> {
    let id = conn
        .prepare_cached(
            "SELECT id FROM folders WHERE account_id = ?1 AND parent_id IS ?2 AND name = ?3",
        )?
        .query_row(params![account_id.0, parent_id.map(|p| p.0), name], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(id.map(FolderId))
}

/// Stores a folder's message and unread counts, as the sidebar shows them.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_folder_counts(
    conn: &Connection,
    folder_id: FolderId,
    total: u32,
    unread: u32,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE folders SET total_count = ?2, unread_count = ?3 WHERE id = ?1",
        params![folder_id.0, total, unread],
    )?;
    Ok(())
}

// ANCHOR: recount_folder
/// Recomputes a folder's message and unread counts from its rows.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn recount_folder(conn: &Connection, folder_id: FolderId) -> Result<(), StoreError> {
    conn.prepare_cached(
        "UPDATE folders SET
           total_count = (SELECT count(*) FROM message_locations WHERE folder_id = ?1),
           unread_count = (SELECT count(*) FROM message_locations l
                           JOIN messages m ON m.id = l.message_id
                           WHERE l.folder_id = ?1 AND m.flags & 1 = 0)
         WHERE id = ?1",
    )?
    .execute([folder_id.0])?;
    Ok(())
}
// ANCHOR_END: recount_folder
