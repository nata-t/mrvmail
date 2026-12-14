use mrv_types::{AccountId, FolderFlags, FolderId};

use super::*;
use crate::repos::accounts::{AccountKind, NewAccount, insert_account};
use crate::repos::test_db;

fn local_account(conn: &rusqlite::Connection) -> AccountId {
    let account = NewAccount {
        kind: AccountKind::Local,
        display_name: "Local Folders",
        email: None,
        created_at: 0,
    };
    insert_account(conn, &account).unwrap()
}

fn folder(
    conn: &rusqlite::Connection,
    account_id: AccountId,
    parent_id: Option<FolderId>,
    name: &str,
) -> FolderId {
    let flags = if name == "Inbox" {
        FolderFlags::INBOX
    } else {
        FolderFlags::MAIL
    };
    let sort_order = (name == "Inbox").then_some(0);
    let new = NewFolder {
        account_id,
        parent_id,
        name,
        flags,
        sort_order,
    };
    insert_folder(conn, &new).unwrap()
}

#[test]
fn the_tree_nests_children_under_their_parent() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    let inbox = folder(&conn, account, None, "Inbox");
    folder(&conn, account, Some(inbox), "Work");
    folder(&conn, account, None, "Archive 2020");

    let tree = folder_tree(&conn, account).unwrap();
    let names: Vec<_> = tree.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Inbox", "Archive 2020"]);
    assert_eq!(tree[0].flags, FolderFlags::INBOX.bits());
    assert_eq!(tree[0].children.len(), 1);
    assert_eq!(tree[0].children[0].name, "Work");
    assert_eq!(tree[0].children[0].parent_id, Some(inbox));
}

#[test]
fn unnumbered_siblings_sort_by_name_after_numbered_ones() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    folder(&conn, account, None, "Zebra");
    folder(&conn, account, None, "Apple");
    folder(&conn, account, None, "Inbox");
    let names: Vec<_> = folder_tree(&conn, account)
        .unwrap()
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["Inbox", "Apple", "Zebra"]);
}

#[test]
fn the_tree_only_holds_the_asked_account() {
    let (_dir, conn) = test_db();
    let first = local_account(&conn);
    let second = local_account(&conn);
    folder(&conn, first, None, "Inbox");
    assert_eq!(folder_tree(&conn, second).unwrap(), Vec::new());
}

#[test]
fn a_parent_cannot_hold_two_children_with_one_name() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    let inbox = folder(&conn, account, None, "Inbox");
    folder(&conn, account, Some(inbox), "Work");
    let again = NewFolder {
        account_id: account,
        parent_id: Some(inbox),
        name: "Work",
        flags: FolderFlags::MAIL,
        sort_order: None,
    };
    assert!(insert_folder(&conn, &again).is_err());
}

#[test]
fn counts_are_stored() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    let inbox = folder(&conn, account, None, "Inbox");
    set_folder_counts(&conn, inbox, 120, 7).unwrap();
    let tree = folder_tree(&conn, account).unwrap();
    assert_eq!((tree[0].total_count, tree[0].unread_count), (120, 7));
}

#[test]
fn an_account_cannot_hold_two_top_level_folders_with_one_name() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    folder(&conn, account, None, "Inbox");
    let again = NewFolder {
        account_id: account,
        parent_id: None,
        name: "Inbox",
        flags: FolderFlags::INBOX,
        sort_order: None,
    };
    assert!(insert_folder(&conn, &again).is_err());
}

#[test]
fn recount_counts_locations_and_unread_messages() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    let inbox = folder(&conn, account, None, "Inbox");
    for flags in [0, 1, 0] {
        conn.execute(
            "INSERT INTO messages (account_id, date, received_at, flags) VALUES (?1, 0, 0, ?2)",
            [account.0, flags],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO message_locations (message_id, folder_id) VALUES (?1, ?2)",
            [id, inbox.0],
        )
        .unwrap();
    }
    recount_folder(&conn, inbox).unwrap();
    let tree = folder_tree(&conn, account).unwrap();
    assert_eq!((tree[0].total_count, tree[0].unread_count), (3, 2));
}

#[test]
fn find_folder_matches_name_and_parent() {
    let (_dir, conn) = test_db();
    let account = local_account(&conn);
    let inbox = folder(&conn, account, None, "Inbox");
    let work = folder(&conn, account, Some(inbox), "Work");
    assert_eq!(
        find_folder(&conn, account, None, "Inbox").unwrap(),
        Some(inbox)
    );
    assert_eq!(
        find_folder(&conn, account, Some(inbox), "Work").unwrap(),
        Some(work)
    );
    assert_eq!(find_folder(&conn, account, None, "Work").unwrap(), None);
}
