use super::*;
use crate::ThreadingPrefs;

fn msg(key: i64, id: &str, refs: &[&str]) -> JwzMessage {
    JwzMessage {
        key,
        message_id: Some(id.to_owned()),
        references: refs.iter().map(|r| (*r).to_owned()).collect(),
        subject_key: String::new(),
        has_re: !refs.is_empty(),
    }
}

fn strict(messages: &[JwzMessage]) -> Threading {
    thread_batch(messages, &ThreadingPrefs::default())
}

fn thread(keys: &[i64], root: Option<i64>) -> JwzThread {
    JwzThread {
        messages: keys.to_vec(),
        root,
    }
}

#[test]
fn a_missing_parent_keeps_its_two_replies_together() {
    // Both reply to <a>, which we don't have.
    let t = strict(&[msg(1, "b", &["a"]), msg(2, "c", &["a"])]);
    assert_eq!(t.threads, [thread(&[1, 2], None)]);
    assert_eq!(t.parents[&1], None);
    assert_eq!(t.parents[&2], None);
}

#[test]
fn a_missing_middle_message_is_skipped_for_the_parent() {
    // c replies to b, which replies to a; b is missing.
    let t = strict(&[msg(1, "a", &[]), msg(3, "c", &["a", "b"])]);
    assert_eq!(t.threads, [thread(&[1, 3], Some(1))]);
    assert_eq!(t.parents[&3], Some(1));
}

#[test]
fn a_single_child_replaces_an_empty_root() {
    // Only one reply to a missing <a>: that reply is the thread's root.
    let t = strict(&[msg(1, "b", &["a"]), msg(2, "c", &["a", "b"])]);
    assert_eq!(t.threads, [thread(&[1, 2], Some(1))]);
    assert_eq!(t.parents[&2], Some(1));
}

#[test]
fn reference_loops_are_refused() {
    let t = strict(&[msg(1, "a", &["b"]), msg(2, "b", &["a"])]);
    assert_eq!(t.threads.len(), 1);
    assert_eq!(t.threads[0].messages, [1, 2]);
    // Exactly one of them got the other as parent; the loop was cut.
    let linked = t.parents.values().filter(|p| p.is_some()).count();
    assert_eq!(linked, 1);
}

#[test]
fn a_self_reference_is_ignored() {
    let t = strict(&[msg(1, "a", &["a"])]);
    assert_eq!(t.threads, [thread(&[1], Some(1))]);
    assert_eq!(t.parents[&1], None);
}

#[test]
fn duplicate_message_ids_stay_separate_messages() {
    let t = strict(&[msg(1, "a", &[]), msg(2, "a", &[]), msg(3, "r", &["a"])]);
    let all: Vec<i64> = t
        .threads
        .iter()
        .flat_map(|th| th.messages.clone())
        .collect();
    assert_eq!(all.len(), 3);
    // The reply goes to the first message that claimed the ID.
    assert_eq!(t.parents[&3], Some(1));
}

#[test]
fn input_order_does_not_change_the_result() {
    let messages = vec![
        msg(1, "a", &[]),
        msg(2, "b", &["a"]),
        msg(3, "c", &["a", "b"]),
        msg(4, "d", &["a", "x"]),
        msg(5, "e", &["y"]),
        msg(6, "f", &["y", "z"]),
    ];
    let expected = strict(&messages);
    let mut reversed = messages.clone();
    reversed.reverse();
    assert_eq!(strict(&reversed), expected);
    let shuffled = [3, 5, 0, 4, 2, 1].map(|i| messages[i].clone());
    assert_eq!(strict(&shuffled), expected);
    assert_eq!(
        expected.threads,
        [thread(&[1, 2, 3, 4], Some(1)), thread(&[5, 6], None)]
    );
    // e and f sit under different missing messages below a missing <y>, so
    // their thread keeps a placeholder root.
    assert_eq!(expected.parents[&4], Some(1));
}

#[test]
fn subject_grouping_only_without_strict_threading_and_only_for_re() {
    let mut original = msg(1, "a", &[]);
    original.subject_key = "Lunch".into();
    let mut reply = msg(2, "b", &[]);
    reply.subject_key = "Lunch".into();
    reply.has_re = true;
    let mut other = msg(3, "c", &[]);
    other.subject_key = "Lunch".into();
    let messages = [original, reply, other];

    assert_eq!(strict(&messages).threads.len(), 3);
    let loose = ThreadingPrefs {
        strict: false,
        ..ThreadingPrefs::default()
    };
    let t = thread_batch(&messages, &loose);
    assert_eq!(t.threads, [thread(&[1, 2], Some(1)), thread(&[3], Some(3))]);
    let all = ThreadingPrefs {
        without_re: true,
        ..loose
    };
    assert_eq!(
        thread_batch(&messages, &all).threads,
        [thread(&[1, 2, 3], Some(1))]
    );
}
