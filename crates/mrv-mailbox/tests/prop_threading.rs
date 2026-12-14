//! Order independence: threading messages one at a time, in any order,
//! gives the same threads and parents as batch JWZ on the whole set.
//!
//! Generated replies usually carry full `References` chains (every ancestor,
//! oldest first); some keep only the last few, as some mailers trim them.
//! Thread grouping must match in every case. Parents are compared only when
//! every chain is complete: with a trimmed chain, batch JWZ learns a missing
//! message's parent from other messages, while a message threaded alone only
//! has its own references. Strict threading is on (the default); subject
//! grouping depends on arrival order, in Thunderbird too (decision 0017).
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use mrv_mailbox::{Incoming, JwzMessage, ThreadingPrefs, thread_batch, thread_message};
use mrv_store::{
    AccountKind, BodyState, NewAccount, NewMessage, Store, insert_account, insert_message,
    insert_references, open_database,
};
use mrv_types::{AccountId, MessageFlags, MessageId};
use proptest::prelude::*;
use rusqlite::Connection;

/// A reply forest: `parents[i]` is an earlier node or none; `missing[i]`
/// means we never received node i; `trimmed[i]` keeps only that many of its
/// last references; `order` is the arrival order.
#[derive(Debug, Clone)]
struct Case {
    parents: Vec<Option<usize>>,
    missing: Vec<bool>,
    trimmed: Vec<Option<usize>>,
    order: Vec<usize>,
}

fn case() -> impl Strategy<Value = Case> {
    (1usize..24).prop_flat_map(|n| {
        let parents =
            prop::collection::vec(prop::option::weighted(0.8, any::<prop::sample::Index>()), n);
        let missing = prop::collection::vec(prop::bool::weighted(0.3), n);
        let trimmed = prop::collection::vec(prop::option::weighted(0.15, 1usize..3), n);
        let order = Just((0..n).collect::<Vec<_>>()).prop_shuffle();
        (parents, missing, trimmed, order).prop_map(
            move |(parents, mut missing, trimmed, order)| {
                let parents = (0..n)
                    .map(|i| parents[i].filter(|_| i > 0).map(|p| p.index(i)))
                    .collect();
                if missing.iter().all(|&m| m) {
                    missing[0] = false;
                }
                Case {
                    parents,
                    missing,
                    trimmed,
                    order,
                }
            },
        )
    })
}

fn id(node: usize) -> String {
    format!("m{node}@prop.invalid")
}

/// Every ancestor's ID, oldest first.
fn references(case: &Case, node: usize) -> Vec<String> {
    let mut chain = Vec::new();
    let mut current = case.parents[node];
    while let Some(p) = current {
        chain.push(id(p));
        current = case.parents[p];
    }
    chain.reverse();
    if let Some(keep) = case.trimmed[node] {
        chain.drain(..chain.len().saturating_sub(keep));
    }
    chain
}

fn present(case: &Case) -> Vec<usize> {
    case.order
        .iter()
        .copied()
        .filter(|&n| !case.missing[n])
        .collect()
}

/// Thread partition and parent map, both keyed by node number.
type Result = (BTreeSet<Vec<i64>>, BTreeMap<i64, Option<i64>>);

fn batch(case: &Case) -> Result {
    let mut messages: Vec<JwzMessage> = present(case)
        .into_iter()
        .map(|n| JwzMessage {
            key: i64::try_from(n).unwrap(),
            message_id: Some(id(n)),
            references: references(case, n),
            subject_key: String::new(),
            has_re: case.parents[n].is_some(),
        })
        .collect();
    messages.sort_by_key(|m| m.key);
    let threading = thread_batch(&messages, &ThreadingPrefs::default());
    let threads = threading.threads.into_iter().map(|t| t.messages).collect();
    (threads, threading.parents)
}

fn insert(conn: &Connection, account: AccountId, case: &Case, node: usize) -> MessageId {
    let row = NewMessage {
        account_id: account,
        rfc_message_id: Some(id(node)),
        thread_id: None,
        date: 0,
        received_at: 0,
        sender: None,
        sender_name: None,
        recipients: None,
        cc_list: None,
        bcc_list: None,
        reply_to: None,
        subject: None,
        subject_key: Some(String::new()),
        size: 0,
        flags: MessageFlags::empty(),
        priority: None,
        has_attachments: false,
        body_state: BodyState::Full,
        blob_hash: None,
    };
    let message = insert_message(conn, &row).unwrap();
    let refs = references(case, node);
    insert_references(conn, message, &refs).unwrap();
    let own = id(node);
    let incoming = Incoming {
        id: message,
        account,
        rfc_message_id: Some(&own),
        references: &refs,
        subject_key: "",
        has_re: case.parents[node].is_some(),
        date: 0,
    };
    thread_message(conn, &incoming, &ThreadingPrefs::default()).unwrap();
    message
}

fn incremental(conn: &Connection, case: &Case) -> Result {
    let local = NewAccount {
        kind: AccountKind::Local,
        display_name: "Local Folders",
        email: None,
        created_at: 0,
    };
    let account = insert_account(conn, &local).unwrap();
    let mut node_of: BTreeMap<i64, i64> = BTreeMap::new();
    for node in present(case) {
        node_of.insert(
            insert(conn, account, case, node).0,
            i64::try_from(node).unwrap(),
        );
    }
    let sql = "SELECT id, thread_id, thread_parent_id FROM messages WHERE account_id = ?1";
    let mut stmt = conn.prepare(sql).unwrap();
    let rows: Vec<(i64, i64, Option<i64>)> = stmt
        .query_map([account.0], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<std::result::Result<_, _>>()
        .unwrap();
    let mut threads: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    let mut parents = BTreeMap::new();
    for (row, thread, parent) in rows {
        threads.entry(thread).or_default().push(node_of[&row]);
        parents.insert(node_of[&row], parent.map(|p| node_of[&p]));
    }
    let threads = threads
        .into_values()
        .map(|mut keys| {
            keys.sort_unstable();
            keys
        })
        .collect();
    (threads, parents)
}

// ANCHOR: property
proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_000))]

    #[test]
    fn prop_threading_matches_batch_jwz_in_any_order(case in case()) {
        thread_local! {
            static DB: (tempfile::TempDir, Connection) = {
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("prop.sqlite");
                drop(Store::open(&path, "test").unwrap());
                let conn = open_database(&path).unwrap();
                (dir, conn)
            };
        }
        let (threads, parents) = batch(&case);
        let (got_threads, got_parents) = DB.with(|(_, conn)| incremental(conn, &case));
        prop_assert_eq!(got_threads, threads);
        if case.trimmed.iter().all(Option::is_none) {
            prop_assert_eq!(got_parents, parents);
        }
    }
}
// ANCHOR_END: property
