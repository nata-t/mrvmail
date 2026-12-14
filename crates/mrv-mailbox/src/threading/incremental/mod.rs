//! Threading one new message at a time, inside the ingest transaction, in
//! the order of Thunderbird's `nsMsgDatabase::ThreadNewHdr`.

mod lookup;
mod merge;
mod reparent;

use mrv_store::{NewThread, StoreError, insert_thread};
use mrv_types::{AccountId, MessageId, ThreadId};
use rusqlite::{Connection, params};

pub use merge::merge_threads;

use crate::ThreadingPrefs;

/// A message just inserted (with no thread yet) that needs threading.
#[derive(Debug, Clone)]
pub struct Incoming<'a> {
    pub id: MessageId,
    pub account: AccountId,
    pub rfc_message_id: Option<&'a str>,
    /// Oldest first, without the message's own ID.
    pub references: &'a [String],
    pub subject_key: &'a str,
    pub has_re: bool,
    pub date: i64,
}

/// Where the message went, and every thread whose rows changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Threaded {
    pub thread: ThreadId,
    pub parent: Option<MessageId>,
    pub touched: Vec<ThreadId>,
}

// ANCHOR: thread_message
/// Threads one message, following `ThreadNewHdr`:
///
/// 1. The nearest reference that resolves to a message gives the parent and
///    the thread.
/// 2. With correct threading, messages that share a missing reference with
///    it (siblings under a placeholder) or that reference it (its replies)
///    give the thread too.
/// 3. Without strict threading, a `Re:` subject (any subject with
///    `without_re`) joins the thread with the same subject.
/// 4. With correct threading, replies that arrived first now get this
///    message as their parent.
/// 5. Otherwise it starts a new thread.
///
/// Where Thunderbird stops at the first thread it finds, this merges every
/// thread the message connects, so the result doesn't depend on arrival
/// order (decision 0017).
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn thread_message(
    conn: &Connection,
    message: &Incoming<'_>,
    prefs: &ThreadingPrefs,
) -> Result<Threaded, StoreError> {
    let parent = lookup::nearest_present(conn, message.account, message.references, message.id)?;
    let mut threads = lookup::connected_threads(conn, message, prefs.correct)?;
    if threads.is_empty() && !prefs.strict && (message.has_re || prefs.without_re) {
        threads.extend(lookup::subject_thread(
            conn,
            message.account,
            message.subject_key,
        )?);
    }
    let thread = settle_thread(conn, message, &threads)?;
    conn.prepare_cached("UPDATE messages SET thread_id = ?2, thread_parent_id = ?3 WHERE id = ?1")?
        .execute(params![message.id.0, thread.0, parent.map(|p| p.0)])?;
    if prefs.correct {
        reparent::adopt_replies(conn, message)?;
    }
    Ok(Threaded {
        thread,
        parent,
        touched: vec![thread],
    })
}
// ANCHOR_END: thread_message

/// The first (oldest) connected thread, with the others merged into it; or a
/// new thread when nothing connects.
fn settle_thread(
    conn: &Connection,
    message: &Incoming<'_>,
    threads: &[ThreadId],
) -> Result<ThreadId, StoreError> {
    if let Some((&keep, absorbed)) = threads.split_first() {
        for &other in absorbed {
            merge_threads(conn, keep, other)?;
        }
        return Ok(keep);
    }
    let new = NewThread {
        account_id: message.account,
        root_message_id: None,
        subject_key: Some(message.subject_key.to_owned()),
        last_date: message.date,
    };
    insert_thread(conn, &new)
}

#[cfg(test)]
#[path = "incremental_tests.rs"]
mod tests;
