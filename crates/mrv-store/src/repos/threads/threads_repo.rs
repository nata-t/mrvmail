use mrv_types::{AccountId, MessageId, ThreadId};
use rusqlite::{Connection, params};

use crate::StoreError;

/// The fields needed to create a thread.
#[derive(Debug, Clone)]
pub struct NewThread {
    pub account_id: AccountId,
    /// `None` while the root is a placeholder for a message we don't have.
    pub root_message_id: Option<MessageId>,
    pub subject_key: Option<String>,
    /// Unix seconds of the newest message.
    pub last_date: i64,
}

/// Creates a thread and returns its ID. Counts start at zero; call
/// [`update_thread_stats`] once its messages are in.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the insert fails.
pub fn insert_thread(conn: &Connection, thread: &NewThread) -> Result<ThreadId, StoreError> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO threads (account_id, root_message_id, subject_key, last_date)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    stmt.execute(params![
        thread.account_id.0,
        thread.root_message_id.map(|m| m.0),
        thread.subject_key,
        thread.last_date
    ])?;
    Ok(ThreadId(conn.last_insert_rowid()))
}

// ANCHOR: update_thread_stats
/// Recomputes a thread's row from its messages:
///
/// - how many messages, how many unread (no Read bit), and the newest date;
/// - the root: the one message with no parent, or NULL when several have
///   none (they hang under a placeholder for a message we don't have);
/// - the subject key: the root's, else the oldest message's.
///
/// A thread with no messages keeps its old date and subject.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn update_thread_stats(conn: &Connection, thread_id: ThreadId) -> Result<(), StoreError> {
    let mut stmt = conn.prepare_cached(
        "UPDATE threads SET
           message_count = (SELECT count(*) FROM messages WHERE thread_id = ?1),
           unread_count = (SELECT count(*) FROM messages WHERE thread_id = ?1 AND flags & 1 = 0),
           last_date = coalesce((SELECT max(date) FROM messages WHERE thread_id = ?1), last_date),
           root_message_id = (SELECT CASE WHEN count(*) = 1 THEN min(id) END FROM messages
                              WHERE thread_id = ?1 AND thread_parent_id IS NULL),
           subject_key = coalesce(
             (SELECT min(subject_key) FROM messages WHERE thread_id = ?1 AND thread_parent_id IS NULL
              HAVING count(*) = 1),
             (SELECT subject_key FROM messages WHERE thread_id = ?1 ORDER BY date, id LIMIT 1),
             subject_key)
         WHERE id = ?1",
    )?;
    stmt.execute([thread_id.0])?;
    Ok(())
}
// ANCHOR_END: update_thread_stats

/// Sets a thread's root message, the first message of the conversation we
/// have (`None` while the root is a placeholder).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the update fails.
pub fn set_thread_root(
    conn: &Connection,
    thread_id: ThreadId,
    root: Option<MessageId>,
) -> Result<(), StoreError> {
    conn.prepare_cached("UPDATE threads SET root_message_id = ?2 WHERE id = ?1")?
        .execute(params![thread_id.0, root.map(|m| m.0)])?;
    Ok(())
}

/// Deletes a thread that no message points at any more, for example after
/// its messages were merged into another thread. Returns whether it existed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if the delete fails, including while messages still
/// belong to the thread.
pub fn delete_thread(conn: &Connection, thread_id: ThreadId) -> Result<bool, StoreError> {
    let removed = conn
        .prepare_cached("DELETE FROM threads WHERE id = ?1")?
        .execute([thread_id.0])?;
    Ok(removed > 0)
}
