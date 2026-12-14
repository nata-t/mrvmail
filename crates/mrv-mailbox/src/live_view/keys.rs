use std::collections::{HashMap, HashSet};

use jiff::tz::TimeZone;
use mrv_store::StoreError;
use mrv_types::{Grouping, MessageId, SortColumn, ThreadId, ViewOptions};
use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};

use super::{ViewFilter, date_group, key_query};

/// One row of a view, by key: what the UI will ask to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowKey {
    Message(MessageId),
    /// A thread row, drawn from its newest message in the view; its
    /// messages follow it when expanded.
    Thread {
        thread: ThreadId,
        newest: MessageId,
    },
    /// A heading above the next `count` messages.
    Group {
        key: String,
        count: u32,
    },
}

/// Which threads are open: all of them or none, with exceptions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Expansion {
    pub all: bool,
    pub toggled: HashSet<ThreadId>,
}

impl Expansion {
    #[must_use]
    pub fn is_expanded(&self, thread: ThreadId) -> bool {
        self.all != self.toggled.contains(&thread)
    }
}

/// Everything a rebuild needs, owned so it can run on a read connection.
#[derive(Debug, Clone)]
pub struct KeyInputs {
    pub filter: ViewFilter,
    pub options: ViewOptions,
    pub expansion: Expansion,
    pub tz: TimeZone,
    /// Unix seconds, for date groups.
    pub now: i64,
}

// ANCHOR: compute_keys
/// Runs the key query and lays out the rows: threads followed by their
/// messages (oldest first) when expanded, or messages under group headings.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn compute_keys(conn: &Connection, inputs: &KeyInputs) -> Result<Vec<RowKey>, StoreError> {
    let (sql, params) = key_query(&inputs.filter, &inputs.options);
    let mut stmt = conn.prepare(&sql)?;
    let threaded = inputs.options.grouping == Grouping::Threaded;
    // Threaded rows carry the newest message's ID in a fourth column.
    let rows: Vec<(i64, Value)> = stmt
        .query_map(params_from_iter(params), |r| {
            let second = if threaded {
                Value::Integer(r.get(3)?)
            } else {
                r.get(1)?
            };
            Ok((r.get(0)?, second))
        })?
        .collect::<Result<_, _>>()?;
    Ok(match inputs.options.grouping {
        Grouping::Unthreaded => rows
            .into_iter()
            .map(|(id, _)| RowKey::Message(MessageId(id)))
            .collect(),
        Grouping::Threaded => with_expanded_threads(conn, inputs, &rows)?,
        Grouping::GroupedBySort => with_group_headers(inputs, rows),
    })
}
// ANCHOR_END: compute_keys

fn with_expanded_threads(
    conn: &Connection,
    inputs: &KeyInputs,
    rows: &[(i64, Value)],
) -> Result<Vec<RowKey>, StoreError> {
    let threads: Vec<(ThreadId, MessageId)> = rows
        .iter()
        .map(|(id, newest)| (ThreadId(*id), MessageId(integer(newest))))
        .collect();
    let open: HashSet<ThreadId> = threads
        .iter()
        .map(|(thread, _)| *thread)
        .filter(|t| inputs.expansion.is_expanded(*t))
        .collect();
    let mut members = if open.is_empty() {
        HashMap::new()
    } else {
        messages_by_thread(conn, &inputs.filter, &open)?
    };
    let mut keys = Vec::with_capacity(threads.len());
    for (thread, newest) in threads {
        keys.push(RowKey::Thread { thread, newest });
        let opened = members.remove(&thread).unwrap_or_default();
        keys.extend(opened.into_iter().map(RowKey::Message));
    }
    Ok(keys)
}

fn integer(value: &Value) -> i64 {
    if let Value::Integer(n) = value { *n } else { 0 }
}

/// The view's messages in open threads, oldest first, in one query.
fn messages_by_thread(
    conn: &Connection,
    filter: &ViewFilter,
    open: &HashSet<ThreadId>,
) -> Result<HashMap<ThreadId, Vec<MessageId>>, StoreError> {
    let (clause, params) = filter.sql_clause();
    let sql = format!(
        "SELECT m.id, m.thread_id FROM messages m WHERE {clause} ORDER BY m.date ASC, m.id ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut out: HashMap<ThreadId, Vec<MessageId>> = HashMap::new();
    for row in stmt.query_map(params_from_iter(params), |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?))
    })? {
        let (id, thread) = row?;
        if let Some(thread) = thread.map(ThreadId).filter(|t| open.contains(t)) {
            out.entry(thread).or_default().push(MessageId(id));
        }
    }
    Ok(out)
}

// ANCHOR: with_group_headers
/// Puts a heading before each run of messages with the same group: the date
/// bucket for a date sort, otherwise the sort value itself.
fn with_group_headers(inputs: &KeyInputs, rows: Vec<(i64, Value)>) -> Vec<RowKey> {
    let mut keys = Vec::with_capacity(rows.len() + 16);
    let mut header_at: Option<usize> = None;
    let mut current: Option<String> = None;
    for (id, value) in rows {
        let group = group_key(inputs, &value);
        if current.as_ref() != Some(&group) {
            header_at = Some(keys.len());
            keys.push(RowKey::Group {
                key: group.clone(),
                count: 0,
            });
            current = Some(group);
        }
        if let Some(RowKey::Group { count, .. }) = header_at.and_then(|at| keys.get_mut(at)) {
            *count += 1;
        }
        keys.push(RowKey::Message(MessageId(id)));
    }
    keys
}
// ANCHOR_END: with_group_headers

fn group_key(inputs: &KeyInputs, value: &Value) -> String {
    match (inputs.options.sort, value) {
        (SortColumn::Date, Value::Integer(date)) => date_group(*date, inputs.now, &inputs.tz).key(),
        (_, Value::Text(text)) => text.clone(),
        (_, Value::Integer(n)) => n.to_string(),
        _ => String::new(),
    }
}
