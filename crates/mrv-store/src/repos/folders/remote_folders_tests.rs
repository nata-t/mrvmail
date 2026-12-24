use mrv_types::{AccountId, FolderFlags, FolderId};
use rusqlite::types::Value;

use super::*;
use crate::repos::accounts::{AccountKind, NewAccount, insert_account};
use crate::repos::test_db;

fn imap_account(conn: &rusqlite::Connection) -> AccountId {
    let account = NewAccount {
        kind: AccountKind::Imap,
        display_name: "alice@mrv.test",
        email: Some("alice@mrv.test"),
        created_at: 0,
    };
    insert_account(conn, &account).unwrap()
}

fn new_folder(
    account_id: AccountId,
    parent_id: Option<FolderId>,
    path: &str,
) -> NewRemoteFolder<'_> {
    NewRemoteFolder {
        account_id,
        parent_id,
        name: path.rsplit('/').next().unwrap_or(path),
        remote_path: path,
        delimiter: Some('/'),
        flags: FolderFlags::MAIL | FolderFlags::IMAP_BOX,
        subscribed: true,
    }
}

#[test]
fn remote_folders_round_trip_with_their_subscription() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let inbox = insert_remote_folder(&conn, &new_folder(account, None, "INBOX")).unwrap();
    let mut work = new_folder(account, Some(inbox), "INBOX/Work");
    work.subscribed = false;
    let work = insert_remote_folder(&conn, &work).unwrap();
    let rows = list_remote_folders(&conn, account).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].remote_path.as_deref(), Some("INBOX"));
    assert!(rows[0].subscribed);
    assert_eq!(rows[1].parent_id, Some(inbox));
    assert_eq!(rows[1].delimiter, Some('/'));
    assert!(!rows[1].subscribed);
    assert_eq!(
        get_folder_property(&conn, work, SUBSCRIBED_PROPERTY).unwrap(),
        Some(Value::Integer(0))
    );
}

#[test]
fn a_remote_path_is_unique_per_account() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    insert_remote_folder(&conn, &new_folder(account, None, "Work")).unwrap();
    let mut again = new_folder(account, None, "Work");
    again.name = "work";
    assert!(insert_remote_folder(&conn, &again).is_err());
    let other = imap_account(&conn);
    insert_remote_folder(&conn, &new_folder(other, None, "Work")).unwrap();
}

#[test]
fn updates_change_what_the_server_said() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let id = insert_remote_folder(&conn, &new_folder(account, None, "Trash")).unwrap();
    let patch = RemoteFolderPatch {
        parent_id: None,
        name: "Trash",
        delimiter: Some('.'),
        flags: FolderFlags::MAIL | FolderFlags::TRASH,
        subscribed: false,
    };
    update_remote_folder(&conn, id, &patch).unwrap();
    set_folder_sort_order(&conn, id, Some(6)).unwrap();
    let row = &list_remote_folders(&conn, account).unwrap()[0];
    assert_eq!(row.flags, FolderFlags::MAIL | FolderFlags::TRASH);
    assert_eq!(row.delimiter, Some('.'));
    assert_eq!(row.sort_order, Some(6));
    assert!(!row.subscribed);
}

#[test]
fn deleting_a_folder_takes_its_children_and_properties() {
    let (_dir, conn) = test_db();
    let account = imap_account(&conn);
    let parent = insert_remote_folder(&conn, &new_folder(account, None, "parent")).unwrap();
    let child =
        insert_remote_folder(&conn, &new_folder(account, Some(parent), "parent/child")).unwrap();
    assert!(delete_folder(&conn, parent).unwrap());
    assert!(!delete_folder(&conn, child).unwrap(), "cascaded already");
    assert_eq!(list_remote_folders(&conn, account).unwrap(), []);
    assert_eq!(
        get_folder_property(&conn, child, SUBSCRIBED_PROPERTY).unwrap(),
        None
    );
}
