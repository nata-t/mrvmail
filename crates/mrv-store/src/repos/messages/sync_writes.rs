//! What an incremental sync writes: server flags over local ones, the
//! server's keywords as tags, and the removal of messages the server no
//! longer has, with thread statistics kept straight.
use mrv_types::{MessageFlags, MessageId, ThreadId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;
use crate::repos::tags::{ensure_tag, tag_message};
use crate::repos::threads::{delete_thread, update_thread_stats};

// ANCHOR: apply_server_flags
/// Replaces the bits the server owns (`MessageFlags::IMAP_SYNCED`) with
/// `server`, keeping every other bit (`HasRe`, `Attachment`, runtime
/// state). Returns whether anything changed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the row can't be read or written.
pub fn apply_server_flags(
    conn: &Connection,
    message: MessageId,
    server: MessageFlags,
) -> Result<bool, StoreError> {
    let current: u32 = conn
        .prepare_cached("SELECT flags FROM messages WHERE id = ?1")?
        .query_row([message.0], |row| row.get(0))?;
    let current = MessageFlags::from_bits_retain(current);
    let next = (current - MessageFlags::IMAP_SYNCED) | (server & MessageFlags::IMAP_SYNCED);
    if next == current {
        return Ok(false);
    }
    conn.prepare_cached("UPDATE messages SET flags = ?2 WHERE id = ?1")?
        .execute(params![message.0, next.bits()])?;
    Ok(true)
}
// ANCHOR_END: apply_server_flags

/// Makes the message's tags exactly the server's keywords
/// (`nsImapMailFolder::HandleCustomFlags`): the server is the source.
/// Returns whether the set changed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a statement fails.
pub fn replace_keywords(
    conn: &Connection,
    message: MessageId,
    keywords: &[String],
) -> Result<bool, StoreError> {
    let mut current: Vec<String> = conn
        .prepare_cached(
            "SELECT t.key FROM tags t JOIN message_tags mt ON mt.tag_id = t.id
             WHERE mt.message_id = ?1",
        )?
        .query_map([message.0], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    current.sort_unstable();
    let mut wanted: Vec<String> = keywords.to_vec();
    wanted.sort_unstable();
    wanted.dedup();
    if current == wanted {
        return Ok(false);
    }
    conn.prepare_cached("DELETE FROM message_tags WHERE message_id = ?1")?
        .execute([message.0])?;
    for keyword in &wanted {
        let tag = ensure_tag(conn, keyword)?;
        tag_message(conn, message, tag)?;
    }
    Ok(true)
}

/// The messages among `ids` that no folder holds any more.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the query fails.
pub fn orphaned_messages(
    conn: &Connection,
    ids: &[MessageId],
) -> Result<Vec<MessageId>, StoreError> {
    let mut stmt =
        conn.prepare_cached("SELECT 1 FROM message_locations WHERE message_id = ?1 LIMIT 1")?;
    let mut orphans = Vec::new();
    for id in ids {
        if !stmt.exists([id.0])? {
            orphans.push(*id);
        }
    }
    Ok(orphans)
}

// ANCHOR: delete_messages
/// Deletes message rows (locations, references, tags and attachments go
/// with them) and refreshes the threads they were in, dropping a thread
/// left empty. Blobs stay for garbage collection. Returns the threads
/// touched.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a statement fails.
pub fn delete_messages(conn: &Connection, ids: &[MessageId]) -> Result<Vec<ThreadId>, StoreError> {
    let mut threads = Vec::new();
    let mut thread_of = conn.prepare_cached("SELECT thread_id FROM messages WHERE id = ?1")?;
    let mut delete = conn.prepare_cached("DELETE FROM messages WHERE id = ?1")?;
    for id in ids {
        let thread: Option<Option<i64>> =
            thread_of.query_row([id.0], |row| row.get(0)).optional()?;
        if let Some(Some(thread)) = thread {
            threads.push(ThreadId(thread));
        }
        delete.execute([id.0])?;
    }
    threads.sort_unstable();
    threads.dedup();
    let mut count = conn.prepare_cached("SELECT count(*) FROM messages WHERE thread_id = ?1")?;
    for thread in &threads {
        let left: i64 = count.query_row([thread.0], |row| row.get(0))?;
        if left == 0 {
            delete_thread(conn, *thread)?;
        } else {
            update_thread_stats(conn, *thread)?;
        }
    }
    Ok(threads)
}
// ANCHOR_END: delete_messages
