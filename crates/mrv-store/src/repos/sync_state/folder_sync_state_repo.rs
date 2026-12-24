//! One row per synced folder: what the last SELECT reported and when the
//! folder last synced. `uid_next` is kept across a SELECT that omits
//! `[UIDNEXT]` (`nsImapMailFolder::UpdateImapMailboxInfo`), which is why the
//! caller merges before `upsert_sync_state` rather than the row resetting.
use mrv_types::FolderId;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::StoreError;

// ANCHOR: folder_sync_state
/// The `folder_sync_state` row. `None` means "never seen".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSyncState {
    pub folder_id: FolderId,
    pub uid_validity: Option<u32>,
    pub uid_next: Option<u32>,
    /// `HIGHESTMODSEQ` of the last sync; `None` without CONDSTORE.
    pub highest_modseq: Option<u64>,
    /// Unix seconds of the last completed sync of any kind.
    pub last_sync_at: Option<i64>,
    /// Unix seconds of the last initial or full sync.
    pub last_full_sync_at: Option<i64>,
    /// Why the last sync failed, cleared by the next success.
    pub last_error: Option<String>,
}
// ANCHOR_END: folder_sync_state

impl FolderSyncState {
    /// A folder never synced: everything unknown.
    #[must_use]
    pub fn empty(folder_id: FolderId) -> Self {
        Self {
            folder_id,
            uid_validity: None,
            uid_next: None,
            highest_modseq: None,
            last_sync_at: None,
            last_full_sync_at: None,
            last_error: None,
        }
    }
}

/// The state of one folder, or `None` if it was never synced.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn get_sync_state(
    conn: &Connection,
    folder_id: FolderId,
) -> Result<Option<FolderSyncState>, StoreError> {
    let state = conn
        .prepare_cached(
            "SELECT folder_id, uid_validity, uid_next, highest_modseq, last_sync_at,
                    last_full_sync_at, last_error
             FROM folder_sync_state WHERE folder_id = ?1",
        )?
        .query_row([folder_id.0], state_from_row)
        .optional()?;
    Ok(state)
}

/// Writes the whole row, replacing an earlier one. Pass `last_error: None`
/// after a successful sync to clear the error.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails, including an unknown folder.
pub fn upsert_sync_state(conn: &Connection, state: &FolderSyncState) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO folder_sync_state (folder_id, uid_validity, uid_next, highest_modseq,
           last_sync_at, last_full_sync_at, last_error)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (folder_id) DO UPDATE SET
           uid_validity = excluded.uid_validity, uid_next = excluded.uid_next,
           highest_modseq = excluded.highest_modseq, last_sync_at = excluded.last_sync_at,
           last_full_sync_at = excluded.last_full_sync_at, last_error = excluded.last_error",
    )?
    .execute(params![
        state.folder_id.0,
        state.uid_validity,
        state.uid_next,
        state.highest_modseq.map(modseq_to_sql),
        state.last_sync_at,
        state.last_full_sync_at,
        state.last_error,
    ])?;
    Ok(())
}

/// Remembers why the last sync failed, keeping the rest of the row (or
/// creating an otherwise empty one for a folder never synced).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the write fails.
pub fn record_sync_error(
    conn: &Connection,
    folder_id: FolderId,
    error: &str,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO folder_sync_state (folder_id, last_error) VALUES (?1, ?2)
         ON CONFLICT (folder_id) DO UPDATE SET last_error = excluded.last_error",
    )?
    .execute(params![folder_id.0, error])?;
    Ok(())
}

/// Forgets the folder's sync state, so the next sync starts over.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails.
pub fn clear_sync_state(conn: &Connection, folder_id: FolderId) -> Result<(), StoreError> {
    conn.prepare_cached("DELETE FROM folder_sync_state WHERE folder_id = ?1")?
        .execute([folder_id.0])?;
    Ok(())
}

fn state_from_row(row: &Row<'_>) -> rusqlite::Result<FolderSyncState> {
    let modseq: Option<i64> = row.get(3)?;
    Ok(FolderSyncState {
        folder_id: FolderId(row.get(0)?),
        uid_validity: row.get(1)?,
        uid_next: row.get(2)?,
        highest_modseq: modseq.map(|m| u64::try_from(m).unwrap_or(0)),
        last_sync_at: row.get(4)?,
        last_full_sync_at: row.get(5)?,
        last_error: row.get(6)?,
    })
}

/// MODSEQ is a 63-bit value (RFC 7162 §3.1.2.1), so it always fits.
pub(crate) fn modseq_to_sql(modseq: u64) -> i64 {
    i64::try_from(modseq).unwrap_or(i64::MAX)
}
