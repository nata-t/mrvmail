//! The tray badge's unread total (10.5.2): which folders count, and the
//! debounced follower that always ends on the latest value.
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use mrv_mailbox::{
    COUNT_INBOX_ONLY, FolderSpec, MailboxService, NoEvents, UNREAD_DEBOUNCE, follow_unread_total,
};
use mrv_store::{SettingScope, Store, set_setting};
use mrv_types::{FolderFlags, FolderId};
use rusqlite::params;
use tokio::sync::watch;

struct Fixture {
    _dir: tempfile::TempDir,
    mailbox: MailboxService,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let mailbox = MailboxService::new(store, Arc::new(NoEvents));
    Fixture { _dir: dir, mailbox }
}

async fn folder(mailbox: &MailboxService, name: &str, flags: FolderFlags, unread: i64) -> FolderId {
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = FolderSpec {
        parent: None,
        name: name.into(),
        flags: FolderFlags::MAIL | flags,
        sort_order: None,
    };
    let id = mailbox.ensure_folder(account, spec).await.unwrap();
    set_unread(mailbox, id, unread).await;
    id
}

async fn set_unread(mailbox: &MailboxService, id: FolderId, unread: i64) {
    mailbox
        .writer()
        .write(move |tx| {
            tx.execute(
                "UPDATE folders SET unread_count = ?2 WHERE id = ?1",
                params![id.0, unread],
            )?;
            Ok(())
        })
        .await
        .unwrap();
}

async fn special_folders(mailbox: &MailboxService) {
    folder(mailbox, "Inbox", FolderFlags::INBOX, 3).await;
    folder(mailbox, "Lists", FolderFlags::empty(), 5).await;
    folder(mailbox, "Sent", FolderFlags::SENT_MAIL, 7).await;
    folder(mailbox, "Junk", FolderFlags::JUNK, 11).await;
    folder(mailbox, "All Mail", FolderFlags::ALL_MAIL, 13).await;
    folder(mailbox, "Search", FolderFlags::VIRTUAL, 17).await;
}

#[tokio::test]
async fn unread_total_counts_only_inboxes_by_default() {
    let f = fixture();
    special_folders(&f.mailbox).await;
    assert_eq!(f.mailbox.unread_total().await.unwrap(), 3);
}

#[tokio::test]
async fn unread_total_adds_plain_folders_when_not_inbox_only() {
    let f = fixture();
    special_folders(&f.mailbox).await;
    f.mailbox
        .writer()
        .write(|tx| set_setting(tx, &SettingScope::App, COUNT_INBOX_ONLY, "false"))
        .await
        .unwrap();
    assert_eq!(f.mailbox.unread_total().await.unwrap(), 3 + 5);
}

#[tokio::test]
async fn unread_total_follower_debounces_and_ends_on_the_latest_value() {
    let f = fixture();
    let inbox = folder(&f.mailbox, "Inbox", FolderFlags::INBOX, 1).await;
    let (ticks, ticked) = watch::channel(0u64);
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&heard);
    let follower = tokio::spawn(follow_unread_total(f.mailbox.clone(), ticked, move |n| {
        sink.lock().unwrap().push(n);
    }));
    tokio::time::sleep(UNREAD_DEBOUNCE / 10).await;
    for unread in [2, 3, 4] {
        set_unread(&f.mailbox, inbox, unread).await;
        ticks.send_modify(|n| *n += 1);
        tokio::time::sleep(UNREAD_DEBOUNCE / 10).await;
    }
    tokio::time::sleep(UNREAD_DEBOUNCE * 2).await;
    // A change with no new total reports nothing.
    ticks.send_modify(|n| *n += 1);
    tokio::time::sleep(UNREAD_DEBOUNCE * 2).await;
    drop(ticks);
    follower.await.unwrap();
    assert_eq!(*heard.lock().unwrap(), vec![1, 4]);
}
