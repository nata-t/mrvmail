//! Writing plans into a real store: parents before children, cascading
//! deletes, flags and subscriptions, and the `compareFolders` order.
use std::sync::Arc;

use mrv_store::{AccountKind, NewAccount, Store, folder_tree, insert_account};
use mrv_types::{AccountId, FolderFlags, FolderNode, RemoteFolder};

use super::*;
use crate::{LocalFolder, plan_reconcile};

pub(crate) async fn store_with_account() -> (tempfile::TempDir, Arc<Store>, AccountId) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let account = store
        .writer()
        .write(|tx| {
            insert_account(
                tx,
                &NewAccount {
                    kind: AccountKind::Imap,
                    display_name: "alice@mrv.test",
                    email: Some("alice@mrv.test"),
                    created_at: 0,
                },
            )
        })
        .await
        .unwrap();
    (dir, store, account)
}

pub(crate) fn remote(path: &str, flags: FolderFlags, subscribed: bool) -> RemoteFolder {
    let (parent, name) = match path.rsplit_once('/') {
        Some((parent, name)) => (Some(parent.to_owned()), name),
        None => (None, path),
    };
    RemoteFolder {
        remote_path: path.to_owned(),
        name: name.to_owned(),
        parent_path: parent,
        delimiter: Some('/'),
        flags: FolderFlags::MAIL | FolderFlags::IMAP_BOX | flags,
        subscribed,
    }
}

/// Plans against the stored rows and applies, as a refresh does.
pub(crate) async fn sync(
    store: &Arc<Store>,
    account: AccountId,
    listing: Vec<RemoteFolder>,
) -> Applied {
    store
        .writer()
        .write(move |tx| {
            let local = LocalFolder::load_all(tx, account)?;
            apply_reconcile(tx, account, &plan_reconcile(&local, &listing))
        })
        .await
        .unwrap()
}

pub(crate) async fn tree(store: &Arc<Store>, account: AccountId) -> Vec<FolderNode> {
    store
        .readers()
        .read(move |conn| folder_tree(conn, account))
        .await
        .unwrap()
}

fn names(nodes: &[FolderNode]) -> Vec<&str> {
    nodes.iter().map(|n| n.name.as_str()).collect()
}

#[tokio::test]
async fn inserts_nest_children_under_parents_whatever_the_listing_order() {
    let (_dir, store, account) = store_with_account().await;
    let listing = vec![
        remote("Projects/2027/Q1", FolderFlags::empty(), true),
        remote("Projects", FolderFlags::empty(), true),
        remote("INBOX", FolderFlags::INBOX, true),
        remote("Projects/2027", FolderFlags::empty(), true),
    ];
    let applied = sync(&store, account, listing).await;
    assert_eq!(applied.inserted.len(), 4);
    let tree = tree(&store, account).await;
    assert_eq!(names(&tree), ["INBOX", "Projects"]);
    assert_eq!(names(&tree[1].children), ["2027"]);
    assert_eq!(names(&tree[1].children[0].children), ["Q1"]);
}

#[tokio::test]
async fn sort_order_puts_special_folders_first_then_names() {
    let (_dir, store, account) = store_with_account().await;
    let listing = vec![
        remote("zeta", FolderFlags::empty(), true),
        remote("Trash", FolderFlags::TRASH, true),
        remote("Folder 10", FolderFlags::empty(), true),
        remote("Folder 2", FolderFlags::empty(), true),
        remote("Sent", FolderFlags::SENT_MAIL, true),
        remote("INBOX", FolderFlags::INBOX, true),
        remote("Drafts", FolderFlags::DRAFTS, true),
        remote("apple", FolderFlags::empty(), true),
    ];
    sync(&store, account, listing).await;
    let tree = tree(&store, account).await;
    let expected = [
        "INBOX",
        "Drafts",
        "Sent",
        "Trash",
        "apple",
        "Folder 2",
        "Folder 10",
        "zeta",
    ];
    assert_eq!(names(&tree), expected);
}

#[tokio::test]
async fn a_second_sync_updates_and_deletes_in_place() {
    let (_dir, store, account) = store_with_account().await;
    let first = vec![
        remote("INBOX", FolderFlags::INBOX, true),
        remote("Old", FolderFlags::empty(), true),
        remote("Old/Deep", FolderFlags::empty(), true),
        remote("Keep", FolderFlags::empty(), true),
    ];
    sync(&store, account, first).await;
    let before = tree(&store, account).await;
    let keep_id = before.iter().find(|n| n.name == "Keep").unwrap().id;
    let second = vec![
        remote("INBOX", FolderFlags::INBOX, true),
        remote("Keep", FolderFlags::JUNK, false),
        remote("New", FolderFlags::empty(), true),
    ];
    let applied = sync(&store, account, second).await;
    assert_eq!(applied.updated, [keep_id]);
    assert_eq!(applied.inserted.len(), 1);
    assert_eq!(applied.deleted.len(), 2, "Old and Old/Deep");
    let after = tree(&store, account).await;
    assert_eq!(names(&after), ["INBOX", "Keep", "New"]);
    let keep = after.iter().find(|n| n.name == "Keep").unwrap();
    assert_eq!(keep.id, keep_id, "the row was updated, not replaced");
    assert!(FolderFlags::from_bits_retain(keep.flags).contains(FolderFlags::JUNK));
    let rows = store
        .readers()
        .read(move |conn| LocalFolder::load_all(conn, account))
        .await
        .unwrap();
    assert!(!rows.iter().find(|r| r.id == keep_id).unwrap().subscribed);
}

#[tokio::test]
async fn an_unchanged_listing_applies_nothing() {
    let (_dir, store, account) = store_with_account().await;
    let listing = vec![
        remote("INBOX", FolderFlags::INBOX, true),
        remote("Work", FolderFlags::empty(), true),
    ];
    sync(&store, account, listing.clone()).await;
    let applied = sync(&store, account, listing).await;
    assert!(!applied.changed());
    assert_eq!(applied, Applied::default());
}

#[tokio::test]
async fn local_only_folders_of_the_account_keep_their_place() {
    let (_dir, store, account) = store_with_account().await;
    let saved_search = mrv_store::NewFolder {
        account_id: account,
        parent_id: None,
        name: "Unread",
        flags: FolderFlags::VIRTUAL,
        sort_order: None,
    };
    store
        .writer()
        .write(move |tx| mrv_store::insert_folder(tx, &saved_search))
        .await
        .unwrap();
    sync(
        &store,
        account,
        vec![remote("INBOX", FolderFlags::INBOX, true)],
    )
    .await;
    assert_eq!(names(&tree(&store, account).await), ["INBOX", "Unread"]);
}
