//! `message_locations` by UID: what sync needs to know about a folder's
//! messages without loading them. Queries run one range of the `UidSet` at
//! a time, so a 50k-message folder costs one `BETWEEN`, not 50k parameters.
use mrv_types::{FolderId, MessageFlags, MessageId, UidSet};
use rusqlite::{Connection, params};

use super::folder_sync_state_repo::modseq_to_sql;
use crate::StoreError;

/// What the server-side flags of a known message look like locally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationFlags {
    pub uid: u32,
    pub message_id: MessageId,
    pub flags: MessageFlags,
    pub modseq: Option<u64>,
}

// ANCHOR: known_uids
/// Every UID the folder has locally, as ranges. An interrupted initial sync
/// resumes by subtracting this from the server's UIDs.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn known_uids(conn: &Connection, folder_id: FolderId) -> Result<UidSet, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT remote_uid FROM message_locations
         WHERE folder_id = ?1 AND remote_uid IS NOT NULL ORDER BY remote_uid",
    )?;
    let uids = stmt.query_map([folder_id.0], |row| row.get::<_, u32>(0))?;
    let mut known = UidSet::new();
    for uid in uids {
        known.insert(uid?);
    }
    Ok(known)
}
// ANCHOR_END: known_uids

/// How many messages with a UID the folder has locally (the local `EXISTS`).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn uid_count(conn: &Connection, folder_id: FolderId) -> Result<u32, StoreError> {
    let count: u32 = conn
        .prepare_cached(
            "SELECT count(*) FROM message_locations
             WHERE folder_id = ?1 AND remote_uid IS NOT NULL",
        )?
        .query_row([folder_id.0], |row| row.get(0))?;
    Ok(count)
}

/// The local flags and MODSEQ of the given UIDs, ascending. UIDs the folder
/// doesn't have are simply absent.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn flags_by_uid(
    conn: &Connection,
    folder_id: FolderId,
    uids: &UidSet,
) -> Result<Vec<LocationFlags>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT l.remote_uid, l.message_id, m.flags, l.modseq
         FROM message_locations l JOIN messages m ON m.id = l.message_id
         WHERE l.folder_id = ?1 AND l.remote_uid BETWEEN ?2 AND ?3
         ORDER BY l.remote_uid",
    )?;
    let mut found = Vec::new();
    for &(low, high) in uids.ranges() {
        let rows = stmt.query_map(params![folder_id.0, low, high], |row| {
            let modseq: Option<i64> = row.get(3)?;
            Ok(LocationFlags {
                uid: row.get(0)?,
                message_id: MessageId(row.get(1)?),
                flags: MessageFlags::from_bits_retain(row.get(2)?),
                modseq: modseq.map(|m| u64::try_from(m).unwrap_or(0)),
            })
        })?;
        for row in rows {
            found.push(row?);
        }
    }
    Ok(found)
}

/// Drops the folder's locations for these UIDs and returns the messages
/// they pointed at, so the caller can delete the ones left with no location
/// (`VANISHED`, or a UID missing from `UID SEARCH ALL`).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a statement fails.
pub fn remove_uids(
    conn: &Connection,
    folder_id: FolderId,
    uids: &UidSet,
) -> Result<Vec<MessageId>, StoreError> {
    let mut select = conn.prepare_cached(
        "SELECT message_id FROM message_locations
         WHERE folder_id = ?1 AND remote_uid BETWEEN ?2 AND ?3 ORDER BY remote_uid",
    )?;
    let mut delete = conn.prepare_cached(
        "DELETE FROM message_locations WHERE folder_id = ?1 AND remote_uid BETWEEN ?2 AND ?3",
    )?;
    let mut removed = Vec::new();
    for &(low, high) in uids.ranges() {
        let ids = select.query_map(params![folder_id.0, low, high], |row| row.get(0))?;
        for id in ids {
            removed.push(MessageId(id?));
        }
        delete.execute(params![folder_id.0, low, high])?;
    }
    Ok(removed)
}

/// Keeps a message's MODSEQ current after a flag update, so a later
/// `CHANGEDSINCE` comparison knows what it already has.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_location_modseq(
    conn: &Connection,
    folder_id: FolderId,
    uid: u32,
    modseq: u64,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "UPDATE message_locations SET modseq = ?3 WHERE folder_id = ?1 AND remote_uid = ?2",
    )?
    .execute(params![folder_id.0, uid, modseq_to_sql(modseq)])?;
    Ok(())
}

/// Up to `limit` header-only messages of the folder with no snippet yet,
/// newest UID first, for the preview fetch (9.2.6).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn headers_missing_snippet(
    conn: &Connection,
    folder_id: FolderId,
    limit: usize,
) -> Result<Vec<(MessageId, u32)>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT m.id, l.remote_uid FROM messages m
         JOIN message_locations l ON l.message_id = m.id
         WHERE l.folder_id = ?1 AND l.remote_uid IS NOT NULL
           AND m.snippet IS NULL AND m.body_state = 1
         ORDER BY l.remote_uid DESC LIMIT ?2",
    )?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = stmt.query_map(params![folder_id.0, limit], |row| {
        Ok((MessageId(row.get(0)?), row.get(1)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Drops every location of the folder and returns the messages they
/// pointed at, for a UIDVALIDITY reset (9.6).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a statement fails.
pub fn remove_all_locations(
    conn: &Connection,
    folder_id: FolderId,
) -> Result<Vec<MessageId>, StoreError> {
    let mut stmt =
        conn.prepare_cached("SELECT message_id FROM message_locations WHERE folder_id = ?1")?;
    let ids = stmt
        .query_map([folder_id.0], |row| row.get(0))?
        .map(|id| id.map(MessageId))
        .collect::<Result<Vec<_>, _>>()?;
    conn.prepare_cached("DELETE FROM message_locations WHERE folder_id = ?1")?
        .execute([folder_id.0])?;
    Ok(ids)
}
