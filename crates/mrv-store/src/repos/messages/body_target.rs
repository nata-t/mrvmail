//! What the body service needs to know to fetch a message's body: how much
//! is stored, how big it is, and where on which server it lives.
use mrv_types::{AccountId, FolderId, MessageId};
use rusqlite::{Connection, OptionalExtension, params};

use super::BodyState;
use crate::StoreError;

/// One place a message can be fetched from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyLocation {
    pub folder: FolderId,
    pub uid: u32,
    /// The server's folder name.
    pub remote_path: String,
}

/// A message as the body fetch sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyTarget {
    pub message: MessageId,
    pub account: AccountId,
    /// `RFC822.SIZE` as the server reported it at header time.
    pub size: u64,
    pub body_state: BodyState,
    pub blob_hash: Option<String>,
    /// Every server folder holding it; empty for a local-only message.
    pub locations: Vec<BodyLocation>,
}

/// The message's body state and server locations; `None` for no such row.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn body_target(conn: &Connection, id: MessageId) -> Result<Option<BodyTarget>, StoreError> {
    let row = conn
        .prepare_cached(
            "SELECT account_id, size, body_state, blob_hash FROM messages WHERE id = ?1",
        )?
        .query_row([id.0], |row| {
            Ok((
                AccountId(row.get(0)?),
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })
        .optional()?;
    let Some((account, size, state, blob_hash)) = row else {
        return Ok(None);
    };
    let mut stmt = conn.prepare_cached(
        "SELECT l.folder_id, l.remote_uid, f.remote_path FROM message_locations l
         JOIN folders f ON f.id = l.folder_id
         WHERE l.message_id = ?1 AND l.remote_uid IS NOT NULL AND f.remote_path IS NOT NULL
         ORDER BY l.folder_id",
    )?;
    let locations = stmt
        .query_map([id.0], |row| {
            Ok(BodyLocation {
                folder: FolderId(row.get(0)?),
                uid: row.get(1)?,
                remote_path: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(Some(BodyTarget {
        message: id,
        account,
        size: u64::try_from(size).unwrap_or(0),
        body_state: body_state_from(state),
        blob_hash,
        locations,
    }))
}

/// Records a downloaded body: its state and where the bytes are.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_message_body(
    conn: &Connection,
    id: MessageId,
    state: BodyState,
    blob_hash: &str,
) -> Result<(), StoreError> {
    conn.prepare_cached("UPDATE messages SET body_state = ?2, blob_hash = ?3 WHERE id = ?1")?
        .execute(params![id.0, state as i64, blob_hash])?;
    Ok(())
}

/// `messages.body_state` as stored; anything unknown reads as nothing.
#[must_use]
pub fn body_state_from(value: i64) -> BodyState {
    match value {
        1 => BodyState::Headers,
        2 => BodyState::Partial,
        3 => BodyState::Full,
        _ => BodyState::None,
    }
}
