use std::collections::{BTreeMap, BTreeSet};

use mrv_store::{NewThread, StoreError, insert_thread};
use mrv_types::{AccountId, MessageFlags};
use rusqlite::{Connection, params};

use super::{JwzMessage, ThreadingPrefs, refresh_threads, thread_batch};

/// What a rebuild did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RebuildReport {
    pub messages: usize,
    pub threads: usize,
}

// ANCHOR: rebuild_threads
/// Re-threads a whole account with batch JWZ, for example after a threading
/// preference changes. Runs in the caller's transaction: either every thread
/// is replaced or none is.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub fn rebuild_threads(
    conn: &Connection,
    account: AccountId,
    prefs: &ThreadingPrefs,
) -> Result<RebuildReport, StoreError> {
    let messages = load_messages(conn, account)?;
    let threading = thread_batch(&messages, prefs);
    conn.execute(
        "UPDATE messages SET thread_id = NULL, thread_parent_id = NULL WHERE account_id = ?1",
        [account.0],
    )?;
    conn.execute("DELETE FROM threads WHERE account_id = ?1", [account.0])?;
    let mut created = BTreeSet::new();
    for thread in &threading.threads {
        let id = insert_thread(
            conn,
            &NewThread {
                account_id: account,
                root_message_id: None,
                subject_key: None,
                last_date: 0,
            },
        )?;
        for &message in &thread.messages {
            conn.prepare_cached("UPDATE messages SET thread_id = ?2 WHERE id = ?1")?
                .execute(params![message, id.0])?;
        }
        created.insert(id);
    }
    for (&message, &parent) in &threading.parents {
        conn.prepare_cached("UPDATE messages SET thread_parent_id = ?2 WHERE id = ?1")?
            .execute(params![message, parent])?;
    }
    refresh_threads(conn, &created)?;
    Ok(RebuildReport {
        messages: messages.len(),
        threads: created.len(),
    })
}
// ANCHOR_END: rebuild_threads

/// Every message of the account as threading sees it, in row order.
fn load_messages(conn: &Connection, account: AccountId) -> Result<Vec<JwzMessage>, StoreError> {
    let mut refs: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let mut stmt = conn.prepare(
        "SELECT r.message_id, r.ref_rfc_id FROM message_references r JOIN messages m ON m.id = r.message_id
         WHERE m.account_id = ?1 ORDER BY r.message_id, r.position",
    )?;
    for row in stmt.query_map([account.0], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })? {
        let (message, reference) = row?;
        refs.entry(message).or_default().push(reference);
    }
    let mut stmt = conn.prepare(
        "SELECT id, rfc_message_id, coalesce(subject_key, ''), flags FROM messages WHERE account_id = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([account.0], |r| {
        let key: i64 = r.get(0)?;
        let flags = MessageFlags::from_bits_truncate(r.get(3)?);
        Ok(JwzMessage {
            key,
            message_id: r.get(1)?,
            references: refs.get(&key).cloned().unwrap_or_default(),
            subject_key: r.get(2)?,
            has_re: flags.contains(MessageFlags::HAS_RE),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
