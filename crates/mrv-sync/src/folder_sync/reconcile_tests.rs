//! Ported from `TB/mailnews/db/panorama/test/xpcshell/test_reconcile.js`,
//! `TB/mailnews/imap/test/unit/test_mailboxes.js` and
//! `test_imapDeleteFolderDotDelimiter.js`.
use mrv_types::{FolderFlags, FolderId, RemoteFolder};

use super::*;

fn local(id: i64, path: &str, flags: FolderFlags) -> LocalFolder {
    LocalFolder {
        id: FolderId(id),
        remote_path: Some(path.to_owned()),
        name: path.rsplit(['/', '.']).next().unwrap_or(path).to_owned(),
        parent_id: None,
        flags: FolderFlags::MAIL | FolderFlags::IMAP_BOX | flags,
        subscribed: true,
        delimiter: Some('/'),
        total_count: 0,
        unread_count: 0,
    }
}

fn remote(path: &str, flags: FolderFlags) -> RemoteFolder {
    remote_with(path, flags, '/')
}

fn remote_with(path: &str, flags: FolderFlags, delimiter: char) -> RemoteFolder {
    let (parent, name) = match path.rsplit_once(delimiter) {
        Some((parent, name)) => (Some(parent.to_owned()), name),
        None => (None, path),
    };
    RemoteFolder {
        remote_path: path.to_owned(),
        name: name.to_owned(),
        parent_path: parent,
        delimiter: Some(delimiter),
        flags: FolderFlags::MAIL | FolderFlags::IMAP_BOX | flags,
        subscribed: true,
    }
}

const NONE: FolderFlags = FolderFlags::empty();

// test_reconcile.js, testReconcile: "siblîng" stays, "child" (with its
// grandchild) goes, "inserted" is added. The server sends the name
// decomposed (i + combining circumflex); the row holds it composed.
#[test]
fn inserts_keeps_and_deletes_like_panorama() {
    let rows = [
        local(4, "parent/child", NONE),
        local(1, "parent/child/grandchild", NONE),
        local(2, "parent/sibl\u{ee}ng", NONE),
        local(6, "parent", NONE),
    ];
    let listing = [
        remote("parent", NONE),
        remote("parent/sibli\u{302}ng", NONE),
        remote("parent/inserted", NONE),
    ];
    let plan = plan_reconcile(&rows, &listing);
    assert_eq!(plan.inserts, [remote("parent/inserted", NONE)]);
    assert_eq!(plan.deletes, [FolderId(1), FolderId(4)]);
    assert_eq!(plan.updates, [], "the decomposed name is the same folder");
}

// test_reconcile.js: folders with the Virtual flag are never removed.
#[test]
fn virtual_and_local_only_folders_survive() {
    let saved_search = LocalFolder {
        remote_path: None,
        ..local(9, "Unread", FolderFlags::VIRTUAL)
    };
    let virtual_remote = local(8, "Starred", FolderFlags::VIRTUAL);
    let rows = [saved_search, virtual_remote, local(3, "Old", NONE)];
    let plan = plan_reconcile(&rows, &[remote("INBOX", FolderFlags::INBOX)]);
    assert_eq!(plan.deletes, [FolderId(3)]);
    assert_eq!(plan.inserts.len(), 1);
}

// test_mailboxes.js: the listing's roles and subscriptions replace ours,
// but the flags the client owns stay.
#[test]
fn server_flags_win_except_client_flags() {
    let rows = [
        local(1, "INBOX", FolderFlags::INBOX | FolderFlags::FAVORITE),
        local(2, "TRASH", FolderFlags::CHECK_NEW),
        local(3, "Unsubscribed box", NONE),
    ];
    let mut unsubscribed = remote("Unsubscribed box", NONE);
    unsubscribed.subscribed = false;
    let listing = [
        remote("INBOX", FolderFlags::INBOX),
        remote("TRASH", FolderFlags::TRASH),
        unsubscribed,
    ];
    let plan = plan_reconcile(&rows, &listing);
    assert!(plan.inserts.is_empty() && plan.deletes.is_empty());
    let ids: Vec<i64> = plan.updates.iter().map(|u| u.id.0).collect();
    assert_eq!(ids, [2, 3], "INBOX changed nothing: FAVORITE is ours");
    let trash = &plan.updates[0].remote.flags;
    assert!(trash.contains(FolderFlags::TRASH | FolderFlags::CHECK_NEW));
    assert!(!plan.updates[1].remote.subscribed);
}

#[test]
fn an_unchanged_tree_plans_nothing() {
    let rows = [
        local(1, "INBOX", FolderFlags::INBOX),
        local(2, "Work", NONE),
    ];
    let listing = [remote("INBOX", FolderFlags::INBOX), remote("Work", NONE)];
    assert_eq!(plan_reconcile(&rows, &listing), ReconcilePlan::default());
}

// test_imapDeleteFolderDotDelimiter.js: with `.` as the delimiter, a
// deleted "parent.my child" leaves "parent" alone.
#[test]
fn a_dot_delimited_child_is_deleted_alone() {
    let rows = [
        LocalFolder {
            delimiter: Some('.'),
            ..local(1, "INBOX", FolderFlags::INBOX)
        },
        LocalFolder {
            delimiter: Some('.'),
            ..local(2, "parent", NONE)
        },
        LocalFolder {
            delimiter: Some('.'),
            ..local(3, "parent.my child", NONE)
        },
    ];
    let listing = [
        remote_with("INBOX", FolderFlags::INBOX, '.'),
        remote_with("parent", NONE, '.'),
    ];
    let plan = plan_reconcile(&rows, &listing);
    assert_eq!(plan.deletes, [FolderId(3)]);
    assert_eq!(plan.updates, []);
}

// A listing is complete or it isn't used at all: an empty listing is a
// complete listing of an empty server, so everything remote goes.
#[test]
fn an_empty_listing_deletes_every_remote_folder() {
    let rows = [
        local(1, "INBOX", FolderFlags::INBOX),
        local(2, "Work", NONE),
    ];
    let plan = plan_reconcile(&rows, &[]);
    assert_eq!(plan.deletes, [FolderId(1), FolderId(2)]);
}
