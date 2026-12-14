//! The sidebar's folder tree from the mailbox service.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use mrv_mailbox::{FolderSpec, MailboxService, NoEvents};
use mrv_store::Store;
use mrv_types::{FolderFlags, FolderId};

#[tokio::test]
async fn a_new_profile_lists_an_empty_local_folders_account() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let mailbox = MailboxService::new(store, Arc::new(NoEvents));
    let roots = mailbox.list_folders().await.unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].name, "Local Folders");
    assert_eq!(roots[0].id, FolderId(-roots[0].account_id.0));
    assert_eq!(roots[0].children, Vec::new());
    // Listing again doesn't create a second account.
    assert_eq!(mailbox.list_folders().await.unwrap().len(), 1);
}

#[tokio::test]
async fn folders_hang_below_their_account_root() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let mailbox = MailboxService::new(store, Arc::new(NoEvents));
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = |parent, name: &str| FolderSpec {
        parent,
        name: name.into(),
        flags: FolderFlags::MAIL,
        sort_order: None,
    };
    let inbox = mailbox
        .ensure_folder(account, spec(None, "Inbox"))
        .await
        .unwrap();
    mailbox
        .ensure_folder(account, spec(Some(inbox), "Work"))
        .await
        .unwrap();

    let roots = mailbox.list_folders().await.unwrap();
    let top = &roots[0].children[0];
    assert_eq!(
        (top.name.as_str(), top.parent_id),
        ("Inbox", Some(roots[0].id))
    );
    assert_eq!(top.children[0].parent_id, Some(inbox));
}
