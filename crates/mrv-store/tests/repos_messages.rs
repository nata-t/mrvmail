//! Message and thread repositories against a real, migrated store.
#![allow(clippy::unwrap_used)]

use mrv_store::{
    AccountKind, BodyState, Location, NewAccount, NewFolder, NewMessage, NewThread, Store,
    StoreError, delete_thread, insert_account, insert_folder, insert_location, insert_message,
    insert_references, insert_thread, message_ids_in_folder_with_blob, update_thread_stats,
};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId, ThreadId};
use rusqlite::Connection;

/// The rows every test starts with: a Local Folders account, Inbox and Archives.
#[derive(Clone, Copy)]
struct Ids {
    account: AccountId,
    inbox: FolderId,
    archive: FolderId,
}

struct Fixture {
    _dir: TempDataDir,
    store: Store,
    ids: Ids,
}

impl Fixture {
    async fn new() -> Self {
        let dir = TempDataDir::new();
        let store = Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap();
        let ids = store.writer().write(|conn| seed(conn)).await.unwrap();
        Self {
            _dir: dir,
            store,
            ids,
        }
    }

    /// Runs `job` as one write, the way ingest will.
    async fn run(
        &self,
        job: impl FnOnce(&Connection, Ids) -> Result<(), StoreError> + Send + 'static,
    ) {
        let ids = self.ids;
        self.store
            .writer()
            .write(move |tx| job(tx, ids))
            .await
            .unwrap();
    }
}

fn seed(conn: &Connection) -> Result<Ids, StoreError> {
    let local = NewAccount {
        kind: AccountKind::Local,
        display_name: "Local Folders",
        email: None,
        created_at: 0,
    };
    let account = insert_account(conn, &local)?;
    let folder = |name, flags| NewFolder {
        account_id: account,
        parent_id: None,
        name,
        flags,
        sort_order: None,
    };
    let inbox = insert_folder(conn, &folder("Inbox", FolderFlags::INBOX))?;
    let archive = insert_folder(conn, &folder("Archives", FolderFlags::ARCHIVE))?;
    Ok(Ids {
        account,
        inbox,
        archive,
    })
}

fn message(account: AccountId, blob: &str, date: i64, flags: MessageFlags) -> NewMessage {
    NewMessage {
        account_id: account,
        rfc_message_id: Some(format!("{blob}@example.invalid")),
        thread_id: None,
        date,
        received_at: date,
        sender: Some("Ann <ann@example.invalid>".into()),
        sender_name: Some("Ann".into()),
        recipients: Some("bob@example.invalid".into()),
        cc_list: None,
        bcc_list: None,
        reply_to: None,
        subject: Some("Re: Lunch".into()),
        subject_key: Some("Lunch".into()),
        size: 1234,
        flags,
        priority: None,
        has_attachments: false,
        body_state: BodyState::Full,
        blob_hash: Some(blob.into()),
    }
}

fn put(conn: &Connection, m: &NewMessage, folder: FolderId) -> MessageId {
    let id = insert_message(conn, m).unwrap();
    let at = Location {
        message_id: id,
        folder_id: folder,
        remote_uid: None,
        modseq: None,
    };
    insert_location(conn, &at).unwrap();
    id
}

fn column_list<T: rusqlite::types::FromSql>(conn: &Connection, sql: &str, column: usize) -> Vec<T> {
    let mut stmt = conn.prepare(sql).unwrap();
    stmt.query_map([], |r| r.get(column))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn a_message_round_trips_with_its_references() {
    Fixture::new()
        .await
        .run(|conn, ids| {
            let id = put(
                conn,
                &message(ids.account, "aa", 100, MessageFlags::READ),
                ids.inbox,
            );
            insert_references(conn, id, &["root@x".into(), "parent@x".into()])?;
            let row: (String, String, u32, i64) = conn.query_row(
                "SELECT subject, subject_key, flags, body_state FROM messages WHERE id = ?1",
                [id.0],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
            assert_eq!(row, ("Re: Lunch".into(), "Lunch".into(), 1, 3));
            let refs: Vec<String> = column_list(
                conn,
                "SELECT ref_rfc_id FROM message_references ORDER BY position",
                0,
            );
            assert_eq!(refs, ["root@x", "parent@x"]);
            Ok(())
        })
        .await;
}

#[tokio::test]
async fn blob_lookup_is_per_folder() {
    Fixture::new()
        .await
        .run(|conn, ids| {
            let id = put(
                conn,
                &message(ids.account, "aa", 100, MessageFlags::empty()),
                ids.inbox,
            );
            put(
                conn,
                &message(ids.account, "bb", 100, MessageFlags::empty()),
                ids.archive,
            );
            assert_eq!(
                message_ids_in_folder_with_blob(conn, ids.inbox, "aa")?,
                [id]
            );
            assert_eq!(
                message_ids_in_folder_with_blob(conn, ids.archive, "aa")?,
                Vec::new()
            );
            assert_eq!(
                message_ids_in_folder_with_blob(conn, ids.inbox, "cc")?,
                Vec::new()
            );
            Ok(())
        })
        .await;
}

#[tokio::test]
async fn blob_lookup_uses_the_blob_index() {
    Fixture::new()
        .await
        .run(|conn, _| {
            let plan: Vec<String> = column_list(
                conn,
                "EXPLAIN QUERY PLAN SELECT m.id FROM messages m
             JOIN message_locations l ON l.message_id = m.id
             WHERE l.folder_id = 1 AND m.blob_hash = 'aa'",
                3,
            );
            assert!(plan.join(" | ").contains("messages_blob_hash"), "{plan:?}");
            Ok(())
        })
        .await;
}

#[tokio::test]
async fn a_folder_holds_a_message_once_and_a_uid_once() {
    Fixture::new()
        .await
        .run(|conn, ids| {
            let id = put(
                conn,
                &message(ids.account, "aa", 100, MessageFlags::empty()),
                ids.inbox,
            );
            let again = Location {
                message_id: id,
                folder_id: ids.inbox,
                remote_uid: None,
                modseq: None,
            };
            assert!(insert_location(conn, &again).is_err());

            let other = insert_message(
                conn,
                &message(ids.account, "bb", 100, MessageFlags::empty()),
            )?;
            let uid = |message_id| Location {
                message_id,
                folder_id: ids.archive,
                remote_uid: Some(7),
                modseq: Some(1),
            };
            insert_location(conn, &uid(id))?;
            assert!(insert_location(conn, &uid(other)).is_err());
            Ok(())
        })
        .await;
}

#[tokio::test]
async fn thread_stats_follow_their_messages() {
    Fixture::new()
        .await
        .run(|conn, ids| {
            let new = NewThread {
                account_id: ids.account,
                root_message_id: None,
                subject_key: Some("Lunch".into()),
                last_date: 50,
            };
            let thread = insert_thread(conn, &new)?;
            for (blob, date, flags) in [
                ("a", 100, MessageFlags::READ),
                ("b", 300, MessageFlags::empty()),
                ("c", 200, MessageFlags::empty()),
            ] {
                let m = NewMessage {
                    thread_id: Some(thread),
                    ..message(ids.account, blob, date, flags)
                };
                put(conn, &m, ids.inbox);
            }
            update_thread_stats(conn, thread)?;
            let stats: (i64, i64, i64) = conn.query_row(
                "SELECT message_count, unread_count, last_date FROM threads WHERE id = ?1",
                [thread.0],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(stats, (3, 2, 300));
            Ok(())
        })
        .await;
}

#[tokio::test]
async fn a_thread_is_deleted_only_once_it_is_empty() {
    Fixture::new()
        .await
        .run(|conn, ids| {
            let new = |date| NewThread {
                account_id: ids.account,
                root_message_id: None,
                subject_key: None,
                last_date: date,
            };
            let (keep, absorb) = (insert_thread(conn, &new(1))?, insert_thread(conn, &new(2))?);
            let m = NewMessage {
                thread_id: Some(absorb),
                ..message(ids.account, "a", 1, MessageFlags::empty())
            };
            put(conn, &m, ids.inbox);
            assert!(delete_thread(conn, absorb).is_err());

            conn.execute(
                "UPDATE messages SET thread_id = ?1 WHERE thread_id = ?2",
                [keep.0, absorb.0],
            )?;
            assert!(delete_thread(conn, absorb)?);
            assert!(!delete_thread(conn, ThreadId(999))?);
            Ok(())
        })
        .await;
}
