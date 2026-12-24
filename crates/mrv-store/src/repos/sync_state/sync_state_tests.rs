use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId, UidSet};
use rusqlite::Connection;

use super::*;
use crate::repos::accounts::{AccountKind, NewAccount, insert_account};
use crate::repos::folders::{NewFolder, insert_folder};
use crate::repos::messages::{BodyState, Location, NewMessage, insert_location, insert_message};
use crate::repos::test_db;

fn seed_folder(conn: &Connection) -> FolderId {
    let account = NewAccount {
        kind: AccountKind::Imap,
        display_name: "alice",
        email: Some("alice@example.org"),
        created_at: 0,
    };
    let account_id = insert_account(conn, &account).unwrap();
    let inbox = NewFolder {
        account_id,
        parent_id: None,
        name: "Inbox",
        flags: FolderFlags::INBOX,
        sort_order: Some(0),
    };
    insert_folder(conn, &inbox).unwrap()
}

fn seed_message(conn: &Connection, folder: FolderId, uid: u32, flags: MessageFlags) -> MessageId {
    let message = NewMessage {
        account_id: AccountId(1),
        rfc_message_id: Some(format!("<{uid}@example.org>")),
        thread_id: None,
        date: i64::from(uid),
        received_at: 0,
        sender: None,
        sender_name: None,
        recipients: None,
        cc_list: None,
        bcc_list: None,
        reply_to: None,
        subject: None,
        subject_key: None,
        size: 100,
        flags,
        priority: None,
        has_attachments: false,
        body_state: BodyState::Headers,
        blob_hash: None,
    };
    let id = insert_message(conn, &message).unwrap();
    let location = Location {
        message_id: id,
        folder_id: folder,
        remote_uid: Some(uid),
        modseq: Some(u64::from(uid) * 10),
    };
    insert_location(conn, &location).unwrap();
    id
}

#[test]
fn sync_state_round_trips_and_clears_its_error() {
    let (_dir, conn) = test_db();
    let folder = seed_folder(&conn);
    assert_eq!(get_sync_state(&conn, folder).unwrap(), None);

    record_sync_error(&conn, folder, "connection reset").unwrap();
    let failed = get_sync_state(&conn, folder).unwrap().unwrap();
    assert_eq!(failed.last_error.as_deref(), Some("connection reset"));
    assert_eq!(failed.uid_validity, None);

    let state = FolderSyncState {
        folder_id: folder,
        uid_validity: Some(1_700_000_000),
        uid_next: Some(501),
        highest_modseq: Some(u64::from(u32::MAX) * 4),
        last_sync_at: Some(1_000),
        last_full_sync_at: Some(900),
        last_error: None,
    };
    upsert_sync_state(&conn, &state).unwrap();
    assert_eq!(get_sync_state(&conn, folder).unwrap().unwrap(), state);

    record_sync_error(&conn, folder, "NO [LIMIT]").unwrap();
    let again = get_sync_state(&conn, folder).unwrap().unwrap();
    assert_eq!(
        again.uid_next,
        Some(501),
        "the error keeps the rest of the row"
    );
    assert_eq!(again.last_error.as_deref(), Some("NO [LIMIT]"));

    clear_sync_state(&conn, folder).unwrap();
    assert_eq!(get_sync_state(&conn, folder).unwrap(), None);
}

#[test]
fn sync_state_goes_with_its_folder() {
    let (_dir, conn) = test_db();
    let folder = seed_folder(&conn);
    record_sync_error(&conn, folder, "x").unwrap();
    assert!(crate::repos::folders::delete_folder(&conn, folder).unwrap());
    assert_eq!(get_sync_state(&conn, folder).unwrap(), None);
    let unknown = upsert_sync_state(&conn, &FolderSyncState::empty(FolderId(99)));
    assert!(unknown.is_err(), "a row needs a real folder");
}

#[test]
fn known_uids_count_and_flags_describe_the_folder() {
    let (_dir, conn) = test_db();
    let folder = seed_folder(&conn);
    for uid in [1, 2, 3, 7, 9] {
        let flags = if uid == 7 {
            MessageFlags::READ
        } else {
            MessageFlags::empty()
        };
        seed_message(&conn, folder, uid, flags);
    }
    assert_eq!(
        known_uids(&conn, folder).unwrap().to_sequence_set(),
        "1:3,7,9"
    );
    assert_eq!(uid_count(&conn, folder).unwrap(), 5);

    let asked = UidSet::parse_sequence_set("2:8,50").unwrap();
    let found = flags_by_uid(&conn, folder, &asked).unwrap();
    let uids: Vec<_> = found.iter().map(|f| f.uid).collect();
    assert_eq!(uids, vec![2, 3, 7], "unknown UIDs are absent");
    assert_eq!(found[2].flags, MessageFlags::READ);
    assert_eq!(found[2].modseq, Some(70));

    set_location_modseq(&conn, folder, 7, 700).unwrap();
    let seven = flags_by_uid(&conn, folder, &UidSet::single(7)).unwrap();
    assert_eq!(seven[0].modseq, Some(700));
}

#[test]
fn remove_uids_returns_the_messages_it_unlinked() {
    let (_dir, conn) = test_db();
    let folder = seed_folder(&conn);
    let ids: Vec<_> = [1, 2, 3, 4]
        .into_iter()
        .map(|uid| seed_message(&conn, folder, uid, MessageFlags::empty()))
        .collect();
    let gone = UidSet::parse_sequence_set("2:3,8").unwrap();
    let removed = remove_uids(&conn, folder, &gone).unwrap();
    assert_eq!(removed, vec![ids[1], ids[2]]);
    assert_eq!(known_uids(&conn, folder).unwrap().to_sequence_set(), "1,4");
    assert_eq!(uid_count(&conn, folder).unwrap(), 2);
    let messages: i64 = conn
        .query_row("SELECT count(*) FROM messages", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        messages, 4,
        "the rows stay until the caller deletes orphans"
    );
}
