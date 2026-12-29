//! `status_changed`: what a `STATUS` reply says about the last sync.
use mrv_store::FolderSyncState;
use mrv_types::{FolderFlags, FolderId};

use super::*;
use crate::FolderStatus;
use crate::folder_sync::LocalFolder;

fn synced() -> FolderSyncState {
    FolderSyncState {
        uid_validity: Some(1),
        uid_next: Some(5),
        highest_modseq: Some(10),
        last_sync_at: Some(100),
        last_full_sync_at: Some(100),
        last_error: None,
        ..FolderSyncState::empty(FolderId(1))
    }
}

fn local() -> LocalFolder {
    LocalFolder {
        id: FolderId(1),
        remote_path: Some("Work".into()),
        name: "Work".into(),
        parent_id: None,
        flags: FolderFlags::empty(),
        subscribed: true,
        delimiter: Some('/'),
        total_count: 4,
        unread_count: 1,
    }
}

fn same() -> FolderStatus {
    FolderStatus {
        messages: 4,
        unseen: 1,
        uid_next: Some(5),
        uid_validity: Some(1),
        highest_modseq: Some(10),
    }
}

/// `status_changed` for a synced folder after `edit` changes the reply.
fn after(edit: impl FnOnce(&mut FolderStatus)) -> bool {
    let mut status = same();
    edit(&mut status);
    status_changed(Some(&synced()), &local(), &status)
}

#[test]
fn status_changed_is_false_for_the_same_reply() {
    assert!(!after(|_| {}));
    // A server that stops sending HIGHESTMODSEQ says nothing new.
    assert!(!after(|s| s.highest_modseq = None));
}

#[test]
fn status_changed_when_never_synced_or_the_last_sync_failed() {
    assert!(status_changed(None, &local(), &same()));
    let failed = FolderSyncState {
        last_error: Some("gone".into()),
        ..synced()
    };
    assert!(status_changed(Some(&failed), &local(), &same()));
}

#[test]
fn status_changed_for_new_uids_a_new_uidvalidity_or_new_flags() {
    assert!(after(|s| s.uid_next = Some(6)), "new mail");
    assert!(after(|s| s.uid_next = None), "no UIDNEXT: can't tell");
    assert!(after(|s| s.uid_validity = Some(2)), "new UIDVALIDITY");
    assert!(after(|s| s.highest_modseq = Some(11)), "flags changed");
}

#[test]
fn status_changed_for_other_counts_without_condstore() {
    assert!(after(|s| s.unseen = 0), "read elsewhere");
    assert!(after(|s| s.messages = 3), "expunged");
}
