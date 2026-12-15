use std::fmt::Write;

use mrv_store::StoreError;
use mrv_types::{AccountId, MessageId, ThreadId};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

use super::Incoming;

/// The message with this Message-ID in the account, the first one if a bug
/// or a copy gave several the same ID.
pub fn find_by_rfc_id(
    conn: &Connection,
    account: AccountId,
    rfc_id: &str,
    except: MessageId,
) -> Result<Option<MessageId>, StoreError> {
    let id = conn
        .prepare_cached(
            "SELECT id FROM messages WHERE account_id = ?1 AND rfc_message_id = ?2 AND id != ?3
             ORDER BY id LIMIT 1",
        )?
        .query_row(params![account.0, rfc_id, except.0], |r| r.get(0))
        .optional()?;
    Ok(id.map(MessageId))
}

// ANCHOR: nearest_present
/// The parent: walking `references` from the last (the direct parent) back
/// to the first, the first one we have.
pub fn nearest_present(
    conn: &Connection,
    account: AccountId,
    references: &[String],
    except: MessageId,
) -> Result<Option<MessageId>, StoreError> {
    for reference in references.iter().rev() {
        if let Some(found) = find_by_rfc_id(conn, account, reference, except)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}
// ANCHOR_END: nearest_present

/// Every thread the message connects to, oldest (lowest ID) first: threads
/// of the messages it references, and with correct threading, threads of
/// messages that reference the same IDs or reference this message. Its own
/// ID only counts when no earlier message holds it; a second copy of an ID
/// is a separate message, as in batch threading.
pub fn connected_threads(
    conn: &Connection,
    message: &Incoming<'_>,
    correct: bool,
) -> Result<Vec<ThreadId>, StoreError> {
    let mut ids: Vec<&str> = message.references.iter().map(String::as_str).collect();
    if let Some(own) = message.rfc_message_id
        && find_by_rfc_id(conn, message.account, own, message.id)?.is_none()
    {
        ids.push(own);
    }
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = connected_threads_sql(ids.len(), correct);
    let values = std::iter::once(Value::from(message.account.0))
        .chain(ids.iter().map(|id| Value::from((*id).to_owned())));
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(values), |r| r.get(0))?;
    Ok(rows.map(|r| r.map(ThreadId)).collect::<Result<_, _>>()?)
}

// ANCHOR: connected_threads_sql
/// The query behind [`connected_threads`] for `count` IDs. ?1 is the account;
/// ?2… are the IDs, used by both halves of the union.
///
/// The second half reads `message_references` through its `ref_rfc_id` index
/// and looks each message up by ID. `CROSS JOIN` fixes that order: with
/// dozens of IDs (a reply deep in a long thread) SQLite's planner otherwise
/// scans every message of the account and probes its references, which made
/// importing 100,000 messages quadratic.
#[must_use]
pub fn connected_threads_sql(count: usize, correct: bool) -> String {
    let marks: Vec<String> = (2..count + 2).map(|n| format!("?{n}")).collect();
    let marks = marks.join(", ");
    let mut sql = format!(
        "SELECT thread_id FROM messages WHERE account_id = ?1 AND rfc_message_id IN ({marks})"
    );
    if correct {
        let _ = write!(
            sql,
            " UNION SELECT m.thread_id FROM message_references r CROSS JOIN messages m
              ON m.id = r.message_id WHERE m.account_id = ?1 AND r.ref_rfc_id IN ({marks})"
        );
    }
    format!("SELECT DISTINCT thread_id FROM ({sql}) WHERE thread_id IS NOT NULL ORDER BY thread_id")
}
// ANCHOR_END: connected_threads_sql

/// The thread whose messages carry this subject key, for subject threading.
pub fn subject_thread(
    conn: &Connection,
    account: AccountId,
    subject_key: &str,
) -> Result<Option<ThreadId>, StoreError> {
    let id = conn
        .prepare_cached(
            "SELECT thread_id FROM messages WHERE account_id = ?1 AND subject_key = ?2
             AND thread_id IS NOT NULL ORDER BY id LIMIT 1",
        )?
        .query_row(params![account.0, subject_key], |r| r.get(0))
        .optional()?;
    Ok(id.map(ThreadId))
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
