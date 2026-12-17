use std::collections::HashMap;
use std::rc::Rc;

use mrv_store::StoreError;
use mrv_types::{GroupHeaderRow, MessageId, MessageRow, ThreadId, ThreadRow, ViewRow};
use rusqlite::types::Value;
use rusqlite::{Connection, Row};

use super::{Expansion, RowKey};
use crate::ingest::bare_address;

pub(crate) const MESSAGE_COLUMNS: &str = "id, thread_id, date, sender, sender_name, recipients, subject, \
                               snippet, flags, has_attachments";

// ANCHOR: fetch_window
/// The rows for a slice of a view's keys, in key order. All the messages it
/// needs (thread rows show their newest) come from one `WHERE id IN
/// rarray(?)` query, and thread counts from one more, so a window costs the
/// same anywhere in a half-million-row list. A message deleted since the
/// view was built is left out.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn fetch_window(
    conn: &Connection,
    keys: &[RowKey],
    expansion: &Expansion,
) -> Result<Vec<ViewRow>, StoreError> {
    let mut message_ids = Vec::new();
    let mut thread_ids = Vec::new();
    for key in keys {
        match key {
            RowKey::Message(id) => message_ids.push(id.0),
            RowKey::Thread { thread, newest } => {
                message_ids.push(newest.0);
                thread_ids.push(thread.0);
            }
            RowKey::Group { .. } => {}
        }
    }
    let mut messages = load_messages(conn, message_ids)?;
    let counts = load_thread_counts(conn, thread_ids)?;
    Ok(keys
        .iter()
        .filter_map(|key| to_row(key, &mut messages, &counts, expansion))
        .collect())
}
// ANCHOR_END: fetch_window

fn to_row(
    key: &RowKey,
    messages: &mut HashMap<MessageId, MessageRow>,
    counts: &HashMap<ThreadId, (u32, u32)>,
    expansion: &Expansion,
) -> Option<ViewRow> {
    Some(match key {
        RowKey::Message(id) => ViewRow::Message(messages.get(id)?.clone()),
        RowKey::Thread { thread, newest } => {
            let (message_count, unread_count) = counts.get(thread).copied().unwrap_or((1, 0));
            ViewRow::Thread(ThreadRow {
                thread_id: *thread,
                newest: messages.get(newest)?.clone(),
                message_count,
                unread_count,
                expanded: expansion.is_expanded(*thread),
            })
        }
        RowKey::Group { key, count } => ViewRow::GroupHeader(GroupHeaderRow {
            key: key.clone(),
            message_count: *count,
        }),
    })
}

fn id_array(ids: Vec<i64>) -> Rc<Vec<Value>> {
    Rc::new(ids.into_iter().map(Value::from).collect())
}

fn load_messages(
    conn: &Connection,
    ids: Vec<i64>,
) -> Result<HashMap<MessageId, MessageRow>, StoreError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!("SELECT {MESSAGE_COLUMNS} FROM messages WHERE id IN rarray(?1)");
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map([id_array(ids)], message_row)?;
    rows.map(|row| row.map(|m| (m.id, m)).map_err(StoreError::from))
        .collect()
}

/// A message as the list draws it. Dates go to the UI in milliseconds; a
/// sender with no display name shows its bare address.
pub(crate) fn message_row(r: &Row<'_>) -> rusqlite::Result<MessageRow> {
    let sender: Option<String> = r.get(3)?;
    let name: Option<String> = r.get(4)?;
    Ok(MessageRow {
        id: MessageId(r.get(0)?),
        thread_id: r.get::<_, Option<i64>>(1)?.map(ThreadId),
        date: r.get::<_, i64>(2)?.saturating_mul(1000),
        sender_name: name.or_else(|| sender.as_deref().and_then(bare_address)),
        sender,
        recipients: r.get(5)?,
        subject: r.get(6)?,
        snippet: r.get(7)?,
        flags: r.get(8)?,
        has_attachments: r.get(9)?,
    })
}

/// Whole-conversation counts from the `threads` row, so a thread shows how
/// many messages it has in every folder, as a conversation view does.
fn load_thread_counts(
    conn: &Connection,
    ids: Vec<i64>,
) -> Result<HashMap<ThreadId, (u32, u32)>, StoreError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let mut stmt = conn.prepare_cached(
        "SELECT id, message_count, unread_count FROM threads WHERE id IN rarray(?1)",
    )?;
    let rows = stmt.query_map([id_array(ids)], |r| {
        Ok((ThreadId(r.get(0)?), (r.get(1)?, r.get(2)?)))
    })?;
    rows.map(|row| row.map_err(StoreError::from)).collect()
}
