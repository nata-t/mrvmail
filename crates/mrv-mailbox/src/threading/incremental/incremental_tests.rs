use mrv_store::{
    AccountKind, BodyState, NewAccount, NewMessage, insert_account, insert_message,
    insert_references, open_database,
};
use mrv_types::MessageFlags;

use super::*;

struct Db {
    _dir: tempfile::TempDir,
    conn: Connection,
    account: AccountId,
    prefs: ThreadingPrefs,
}

fn db() -> Db {
    db_with(ThreadingPrefs::default())
}

fn db_with(prefs: ThreadingPrefs) -> Db {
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
    Db {
        _dir: dir,
        conn,
        account,
        prefs,
    }
}

/// Inserts a message and threads it, as ingest will. `subject` is the
/// subject key and whether it had a reply prefix.
fn add(db: &Db, id: &str, refs: &[&str], subject: (&str, bool)) -> (MessageId, Threaded) {
    let refs: Vec<String> = refs.iter().map(|r| (*r).to_owned()).collect();
    let row = NewMessage {
        account_id: db.account,
        rfc_message_id: Some(id.to_owned()),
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
        subject_key: Some(subject.0.to_owned()),
        size: 0,
        flags: MessageFlags::empty(),
        priority: None,
        has_attachments: false,
        body_state: BodyState::Full,
        blob_hash: None,
    };
    let message_id = insert_message(&db.conn, &row).unwrap();
    insert_references(&db.conn, message_id, &refs).unwrap();
    let incoming = Incoming {
        id: message_id,
        account: db.account,
        rfc_message_id: Some(id),
        references: &refs,
        subject_key: subject.0,
        has_re: subject.1,
        date: 0,
    };
    (
        message_id,
        thread_message(&db.conn, &incoming, &db.prefs).unwrap(),
    )
}

fn plain(db: &Db, id: &str, refs: &[&str]) -> (MessageId, Threaded) {
    add(db, id, refs, ("", false))
}

fn row(db: &Db, id: MessageId) -> (i64, Option<i64>) {
    let sql = "SELECT thread_id, thread_parent_id FROM messages WHERE id = ?1";
    db.conn
        .query_row(sql, [id.0], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
}

fn thread_count(db: &Db) -> i64 {
    db.conn
        .query_row("SELECT count(*) FROM threads", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn step_1_the_nearest_present_reference_gives_parent_and_thread() {
    let db = db();
    let (a, ta) = plain(&db, "a", &[]);
    let (c, tc) = plain(&db, "c", &["a", "b"]);
    assert_eq!((tc.thread, tc.parent), (ta.thread, Some(a)));
    assert_eq!(row(&db, c), (ta.thread.0, Some(a.0)));
}

#[test]
fn step_2_siblings_under_a_missing_parent_share_a_thread() {
    let db = db();
    let (_, tb) = plain(&db, "b", &["x"]);
    let (_, tc) = plain(&db, "c", &["x"]);
    assert_eq!((tc.thread, tc.parent), (tb.thread, None));
}

#[test]
fn step_2_needs_correct_threading() {
    let db = db_with(ThreadingPrefs {
        correct: false,
        ..ThreadingPrefs::default()
    });
    let (_, tb) = plain(&db, "b", &["x"]);
    let (_, tc) = plain(&db, "c", &["x"]);
    assert_ne!(tb.thread, tc.thread);
}

#[test]
fn step_3_subjects_join_only_without_strict_threading() {
    let strict = db();
    add(&strict, "a", &[], ("Lunch", false));
    add(&strict, "r", &[], ("Lunch", true));
    assert_eq!(thread_count(&strict), 2);

    let db = db_with(ThreadingPrefs {
        strict: false,
        ..ThreadingPrefs::default()
    });
    let (_, ta) = add(&db, "a", &[], ("Lunch", false));
    let (_, tr) = add(&db, "r", &[], ("Lunch", true));
    let (_, tn) = add(&db, "n", &[], ("Lunch", false));
    assert_eq!((tr.thread, tr.parent), (ta.thread, None));
    assert_ne!(tn.thread, ta.thread, "no Re: and without_re is off");
}

#[test]
fn step_4_a_late_parent_adopts_its_replies() {
    let db = db();
    let (c, _) = plain(&db, "c", &["a", "b"]);
    let (a, ta) = plain(&db, "a", &[]);
    assert_eq!(row(&db, c), (ta.thread.0, Some(a.0)));
    let (b, tb) = plain(&db, "b", &["a"]);
    assert_eq!((tb.thread, tb.parent), (ta.thread, Some(a)));
    assert_eq!(row(&db, c), (ta.thread.0, Some(b.0)));
    assert_eq!(thread_count(&db), 1);
}

#[test]
fn step_5_an_unrelated_message_starts_a_thread() {
    let db = db();
    let (_, t1) = plain(&db, "a", &[]);
    let (_, t2) = plain(&db, "z", &["q"]);
    assert_ne!(t1.thread, t2.thread);
    assert_eq!(thread_count(&db), 2);
}

#[test]
fn a_message_that_connects_two_threads_merges_them() {
    let db = db();
    let (x, tx) = plain(&db, "x", &["p"]);
    let (y, _) = plain(&db, "y", &["q"]);
    let (_, tz) = plain(&db, "z", &["p", "q"]);
    assert_eq!(tz.thread, tx.thread);
    assert_eq!(row(&db, y).0, tx.thread.0);
    assert_eq!(row(&db, x).0, tx.thread.0);
    assert_eq!(thread_count(&db), 1);
}

#[test]
fn a_duplicate_message_id_does_not_adopt_or_connect() {
    let db = db();
    let (a, ta) = plain(&db, "a", &[]);
    let (_, t_copy) = plain(&db, "a", &[]);
    assert_ne!(t_copy.thread, ta.thread);
    let (_, tr) = plain(&db, "r", &["a"]);
    assert_eq!((tr.thread, tr.parent), (ta.thread, Some(a)));
}

#[test]
fn merge_moves_messages_and_deletes_the_absorbed_thread() {
    let db = db();
    let (a, ta) = plain(&db, "a", &[]);
    let (_, tb) = plain(&db, "b", &[]);
    merge_threads(&db.conn, tb.thread, ta.thread).unwrap();
    assert_eq!(row(&db, a).0, tb.thread.0);
    assert_eq!(thread_count(&db), 1);
    merge_threads(&db.conn, tb.thread, tb.thread).unwrap();
    assert_eq!(thread_count(&db), 1);
}
