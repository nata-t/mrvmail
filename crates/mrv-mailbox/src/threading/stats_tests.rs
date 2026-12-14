use std::collections::BTreeMap;

use mrv_store::{
    AccountKind, BodyState, NewAccount, NewMessage, insert_account, insert_message,
    insert_references, open_database,
};
use mrv_types::{AccountId, MessageFlags};

use super::*;
use crate::{Incoming, ThreadingPrefs, thread_message};

/// (Message-ID, references, date, read, subject key)
type Spec = (
    &'static str,
    &'static [&'static str],
    i64,
    bool,
    &'static str,
);

const BATCH: [Spec; 8] = [
    ("c", &["a", "b"], 30, false, "Plan"),
    ("x", &["p"], 10, true, "Trip"),
    ("y", &["q"], 20, false, "Trip"),
    ("a", &[], 5, true, "Plan"),
    ("b", &["a"], 25, false, "Plan"),
    ("z", &["p", "q"], 40, true, "Trip"),
    ("lone", &[], 7, false, "Alone"),
    ("w", &["gone"], 50, false, "Orphan"),
];

fn new_row(account: AccountId, spec: &Spec) -> NewMessage {
    let (id, _, date, read, subject) = *spec;
    NewMessage {
        account_id: account,
        rfc_message_id: Some(id.into()),
        thread_id: None,
        date,
        received_at: 0,
        sender: None,
        sender_name: None,
        recipients: None,
        cc_list: None,
        bcc_list: None,
        reply_to: None,
        subject: None,
        subject_key: Some(subject.into()),
        size: 0,
        flags: if read {
            MessageFlags::READ
        } else {
            MessageFlags::empty()
        },
        priority: None,
        has_attachments: false,
        body_state: BodyState::Full,
        blob_hash: None,
    }
}

fn ingest(conn: &Connection, account: AccountId, spec: &Spec, touched: &mut BTreeSet<ThreadId>) {
    let (id, refs, date, _, subject) = *spec;
    let refs: Vec<String> = refs.iter().map(|r| (*r).to_owned()).collect();
    let message_id = insert_message(conn, &new_row(account, spec)).unwrap();
    insert_references(conn, message_id, &refs).unwrap();
    let incoming = Incoming {
        id: message_id,
        account,
        rfc_message_id: Some(id),
        references: &refs,
        subject_key: subject,
        has_re: false,
        date,
    };
    touched.extend(
        thread_message(conn, &incoming, &ThreadingPrefs::default())
            .unwrap()
            .touched,
    );
}

/// (count, unread, last date, root, subject) per thread, recounted from scratch.
type Stats = (i64, i64, i64, Option<i64>, String);

type Row = (i64, i64, Option<i64>, i64, i64, String);

fn message_rows(conn: &Connection) -> Vec<Row> {
    let sql = "SELECT id, thread_id, thread_parent_id, flags, date, subject_key FROM messages ORDER BY date, id";
    let mut stmt = conn.prepare(sql).unwrap();
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get(0)?,
            r.get(1)?,
            r.get(2)?,
            r.get(3)?,
            r.get(4)?,
            r.get(5)?,
        ))
    });
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

/// What a thread's row should say, worked out in Rust from its messages.
fn expected_stats(members: &[&Row]) -> Stats {
    let tops: Vec<_> = members.iter().filter(|m| m.2.is_none()).collect();
    let root = (tops.len() == 1).then(|| tops[0].0);
    let subject = if tops.len() == 1 {
        tops[0].5.clone()
    } else {
        members[0].5.clone()
    };
    let unread = members.iter().filter(|m| m.3 & 1 == 0).count();
    let last = members.iter().map(|m| m.4).max().unwrap();
    let count = i64::try_from(members.len()).unwrap();
    (count, i64::try_from(unread).unwrap(), last, root, subject)
}

fn recount(conn: &Connection) -> BTreeMap<i64, Stats> {
    let rows = message_rows(conn);
    let mut out = BTreeMap::new();
    for &(_, thread, ..) in &rows {
        let members: Vec<&Row> = rows.iter().filter(|m| m.1 == thread).collect();
        out.insert(thread, expected_stats(&members));
    }
    out
}

fn stored(conn: &Connection) -> BTreeMap<i64, Stats> {
    let mut stmt = conn
        .prepare("SELECT id, message_count, unread_count, last_date, root_message_id, subject_key FROM threads")
        .unwrap();
    stmt.query_map([], |r| {
        Ok((
            r.get(0)?,
            (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?),
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
fn refreshed_thread_rows_match_a_full_recount() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(mrv_store::Store::open(&path, "test").unwrap());
    let conn = open_database(&path).unwrap();
    let local = NewAccount {
        kind: AccountKind::Local,
        display_name: "Local Folders",
        email: None,
        created_at: 0,
    };
    let account = insert_account(&conn, &local).unwrap();

    let mut touched = BTreeSet::new();
    for spec in &BATCH {
        ingest(&conn, account, spec, &mut touched);
    }
    // Threads merged away are gone; refreshing must skip them quietly.
    refresh_threads(&conn, &touched).unwrap();

    let expected = recount(&conn);
    assert_eq!(stored(&conn), expected);
    // The Plan thread has its real root; Trip's tops are x and y under missing <p> and <q>.
    let roots: Vec<_> = expected
        .values()
        .map(|s| (s.4.as_str(), s.3.is_some()))
        .collect();
    assert_eq!(
        roots,
        [
            ("Plan", true),
            ("Trip", false),
            ("Alone", true),
            ("Orphan", true)
        ]
    );
}
