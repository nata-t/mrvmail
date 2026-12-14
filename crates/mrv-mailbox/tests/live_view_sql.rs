//! Ported from Thunderbird's
//! `mailnews/db/panorama/test/xpcshell/test_liveViewSQL.js`: each view gives
//! the expected SQL clause and parameters, adapted to our schema:
//!
//! - Folders: a message can be in several folders, so `folderId = 2` becomes a
//!   lookup in `message_locations`, and IDs are bound parameters.
//! - Tags: `TAGS_INCLUDE(tags, ?)` becomes a lookup in `message_tags`.
//! - Dates: `[start, end)` in milliseconds, stored as seconds, instead of
//!   `BETWEEN` on microseconds.
//!
//! Beyond the original, every clause runs against real rows and must select
//! exactly the messages `ViewFilter::matches` accepts.
#![allow(clippy::unwrap_used)]

use mrv_mailbox::{MessageMeta, ViewFilter};
use mrv_store::{
    BodyState, Location, NewMessage, ensure_tag, insert_location, insert_message, open_database,
    tag_message,
};
use mrv_types::{AccountId, FolderId, MessageFlags, MessageId, ThreadId, ViewSpec};
use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};

fn clause(spec: &ViewSpec) -> (String, Vec<Value>) {
    ViewFilter::from_spec(spec).unwrap().sql_clause()
}

const IN_LOCATIONS: &str = "m.id IN (SELECT message_id FROM message_locations WHERE folder_id IN";

#[test]
fn test_folder() {
    let (sql, params) = clause(&ViewSpec::Folder(FolderId(2)));
    assert_eq!(sql, format!("{IN_LOCATIONS} (?1))"));
    assert_eq!(params, [Value::Integer(2)]);
}

#[test]
fn test_folders() {
    let (sql, params) = clause(&ViewSpec::Folders(vec![FolderId(2), FolderId(4)]));
    assert_eq!(sql, format!("{IN_LOCATIONS} (?1, ?2))"));
    assert_eq!(params, [Value::Integer(2), Value::Integer(4)]);
    assert!(ViewFilter::from_spec(&ViewSpec::Folders(vec![])).is_err());
}

#[test]
fn test_tag() {
    let (sql, params) = clause(&ViewSpec::Tag("$label2".into()));
    assert!(sql.contains("t.key = ?1"), "{sql}");
    assert_eq!(params, [Value::Text("$label2".into())]);
}

#[test]
fn test_conversation() {
    assert_eq!(
        clause(&ViewSpec::Thread(ThreadId(9))),
        ("m.thread_id = ?1".into(), vec![Value::Integer(9)])
    );
}

#[test]
fn test_unread_messages() {
    assert_eq!(
        clause(&ViewSpec::Unread),
        ("m.flags & 1 = 0".into(), vec![])
    );
}

#[test]
fn test_flagged_messages() {
    assert_eq!(
        clause(&ViewSpec::Flagged),
        ("m.flags & 4 = 4".into(), vec![])
    );
}

#[test]
fn test_date_range() {
    // Thunderbird's range, 1528668000000000–1790841000000000 µs, in our milliseconds.
    let (sql, params) = clause(&ViewSpec::DateRange {
        start: 1_528_668_000_000,
        end: 1_790_841_000_000,
    });
    assert_eq!(sql, "m.date >= ?1 AND m.date < ?2");
    assert_eq!(
        params,
        [Value::Integer(1_528_668_000), Value::Integer(1_790_841_000)]
    );
}

/// (folders, tags, flags, date in seconds, thread) for six messages.
type Row = (&'static [i64], &'static [&'static str], u32, i64, i64);

const ROWS: [Row; 6] = [
    (&[1], &["$label1"], 1, 100, 1),
    (&[1, 2], &[], 0, 200, 1),
    (&[2], &["$label2"], 4, 300, 2),
    (&[3], &["$label1", "$label2"], 5, 400, 3),
    (&[3], &[], 0, 500, 3),
    (&[1], &[], 4, 999, 4),
];

/// One account (ID 1) with folders 1–3 and threads 1–4, then the rows.
fn seed() -> (tempfile::TempDir, Connection, Vec<MessageMeta>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(mrv_store::Store::open(&path, "test").unwrap());
    let conn = open_database(&path).unwrap();
    conn.execute_batch(
        "INSERT INTO accounts (kind, display_name, created_at) VALUES ('local', 'L', 0);
         INSERT INTO folders (account_id, name) VALUES (1, 'A'), (1, 'B'), (1, 'C');
         INSERT INTO threads (account_id, last_date) VALUES (1, 0), (1, 0), (1, 0), (1, 0);",
    )
    .unwrap();
    let metas = ROWS.iter().map(|row| insert_row(&conn, row)).collect();
    (dir, conn, metas)
}

fn new_message(row: &Row) -> NewMessage {
    let &(_, _, flags, date, thread) = row;
    NewMessage {
        account_id: AccountId(1),
        rfc_message_id: None,
        thread_id: Some(ThreadId(thread)),
        date,
        received_at: 0,
        sender: None,
        sender_name: None,
        recipients: None,
        cc_list: None,
        bcc_list: None,
        reply_to: None,
        subject: None,
        subject_key: None,
        size: 0,
        flags: MessageFlags::from_bits_truncate(flags),
        priority: None,
        has_attachments: false,
        body_state: BodyState::Full,
        blob_hash: None,
    }
}

fn insert_row(conn: &Connection, row: &Row) -> MessageMeta {
    let &(folders, tags, flags, date, thread) = row;
    let id = insert_message(conn, &new_message(row)).unwrap();
    for &folder in folders {
        let at = Location {
            message_id: id,
            folder_id: FolderId(folder),
            remote_uid: None,
            modseq: None,
        };
        insert_location(conn, &at).unwrap();
    }
    for &tag in tags {
        tag_message(conn, id, ensure_tag(conn, tag).unwrap()).unwrap();
    }
    MessageMeta {
        id,
        flags: MessageFlags::from_bits_truncate(flags),
        date,
        thread: Some(ThreadId(thread)),
        folders: folders.iter().map(|&f| FolderId(f)).collect(),
        tags: tags.iter().map(|&t| t.to_owned()).collect(),
    }
}

fn selected(conn: &Connection, filter: &ViewFilter) -> Vec<MessageId> {
    let (clause, params) = filter.sql_clause();
    let mut stmt = conn
        .prepare(&format!(
            "SELECT m.id FROM messages m WHERE {clause} ORDER BY m.id"
        ))
        .unwrap();
    let rows = stmt
        .query_map(params_from_iter(params), |r| Ok(MessageId(r.get(0)?)))
        .unwrap();
    rows.collect::<Result<_, _>>().unwrap()
}

#[test]
fn every_clause_selects_what_matches_accepts() {
    let (_dir, conn, metas) = seed();
    let specs = [
        (ViewSpec::Folder(FolderId(1)), 3),
        (ViewSpec::Folders(vec![FolderId(2), FolderId(3)]), 4),
        (ViewSpec::Tag("$label1".into()), 2),
        (ViewSpec::Unread, 4),
        (ViewSpec::Flagged, 3),
        (
            ViewSpec::DateRange {
                start: 200_000,
                end: 500_000,
            },
            3,
        ),
        (
            ViewSpec::DateRange {
                start: 199_001,
                end: 499_999,
            },
            3,
        ),
        (ViewSpec::Thread(ThreadId(3)), 2),
    ];
    for (spec, count) in specs {
        let filter = ViewFilter::from_spec(&spec).unwrap();
        let by_sql = selected(&conn, &filter);
        let by_match: Vec<MessageId> = metas
            .iter()
            .filter(|m| filter.matches(m))
            .map(|m| m.id)
            .collect();
        assert_eq!(by_sql, by_match, "{spec:?}");
        assert_eq!(by_sql.len(), count, "{spec:?}");
    }
}
