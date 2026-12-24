//! Writing a [`ReconcilePlan`] in one writer transaction: parents before
//! children, deletes last, then the sibling order of `compareFolders`.
use std::collections::HashMap;

use mrv_store::{
    NewRemoteFolder, RemoteFolderPatch, StoreError, delete_folder, insert_remote_folder,
    list_remote_folders, set_folder_sort_order, update_remote_folder,
};
use mrv_types::{AccountId, FolderId, RemoteFolder};
use rusqlite::Connection;
use unicode_normalization::UnicodeNormalization;

use super::ReconcilePlan;
use super::sort_order::{FolderSorter, SortableFolder};

/// What a plan changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Applied {
    pub inserted: Vec<FolderId>,
    pub updated: Vec<FolderId>,
    pub deleted: Vec<FolderId>,
}

impl Applied {
    /// Whether the tree looks different now.
    #[must_use]
    pub fn changed(&self) -> bool {
        !(self.inserted.is_empty() && self.updated.is_empty() && self.deleted.is_empty())
    }
}

// ANCHOR: apply_reconcile
/// Applies `plan` to `account`'s folders. Run it inside the writer's
/// transaction, so a failure leaves the tree as it was.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a write fails.
pub fn apply_reconcile(
    conn: &Connection,
    account: AccountId,
    plan: &ReconcilePlan,
) -> Result<Applied, StoreError> {
    let mut ids = known_paths(conn, account, &plan.deletes)?;
    let mut applied = Applied::default();
    for folder in &plan.updates {
        let patch = RemoteFolderPatch {
            parent_id: parent_of(&ids, &folder.remote),
            name: &folder.remote.name,
            delimiter: folder.remote.delimiter,
            flags: folder.remote.flags,
            subscribed: folder.remote.subscribed,
        };
        update_remote_folder(conn, folder.id, &patch)?;
        applied.updated.push(folder.id);
    }
    for folder in parents_first(&plan.inserts) {
        let new = NewRemoteFolder {
            account_id: account,
            parent_id: parent_of(&ids, folder),
            name: &folder.name,
            remote_path: &folder.remote_path,
            delimiter: folder.delimiter,
            flags: folder.flags,
            subscribed: folder.subscribed,
        };
        let id = insert_remote_folder(conn, &new)?;
        ids.insert(nfc(&folder.remote_path), id);
        applied.inserted.push(id);
    }
    for id in &plan.deletes {
        // A child of a deleted parent is already gone through the cascade;
        // it counts as deleted all the same.
        delete_folder(conn, *id)?;
        applied.deleted.push(*id);
    }
    renumber_siblings(conn, account)?;
    Ok(applied)
}
// ANCHOR_END: apply_reconcile

/// The folders that will still exist, by NFC path.
fn known_paths(
    conn: &Connection,
    account: AccountId,
    deletes: &[FolderId],
) -> Result<HashMap<String, FolderId>, StoreError> {
    Ok(list_remote_folders(conn, account)?
        .into_iter()
        .filter(|row| !deletes.contains(&row.id))
        .filter_map(|row| Some((nfc(row.remote_path.as_deref()?), row.id)))
        .collect())
}

/// The parent's row, if the listing named one we know.
fn parent_of(ids: &HashMap<String, FolderId>, folder: &RemoteFolder) -> Option<FolderId> {
    let parent = folder.parent_path.as_deref()?;
    ids.get(&nfc(parent)).copied()
}

/// Shallow paths first, so every parent exists before its children.
fn parents_first(inserts: &[RemoteFolder]) -> Vec<&RemoteFolder> {
    let depth = |folder: &RemoteFolder| {
        folder
            .delimiter
            .map_or(0, |d| folder.remote_path.matches(d).count())
    };
    let mut ordered: Vec<&RemoteFolder> = inserts.iter().collect();
    ordered.sort_by_key(|folder| (depth(folder), folder.remote_path.clone()));
    ordered
}

/// `sort_order` follows `compareFolders` for every sibling group.
fn renumber_siblings(conn: &Connection, account: AccountId) -> Result<(), StoreError> {
    let folders: Vec<SortableFolder> = list_remote_folders(conn, account)?
        .into_iter()
        .map(|row| SortableFolder {
            id: row.id,
            parent_id: row.parent_id,
            name: row.name,
            flags: row.flags,
            sort_order: row.sort_order,
        })
        .collect();
    let Some(sorter) = FolderSorter::new() else {
        tracing::error!("the folder collation is unavailable; keeping the stored order");
        return Ok(());
    };
    for (id, order) in sorter.sort_orders(&folders) {
        set_folder_sort_order(conn, id, Some(order))?;
    }
    Ok(())
}

fn nfc(path: &str) -> String {
    path.nfc().collect()
}

#[cfg(test)]
#[path = "apply_tests.rs"]
pub(crate) mod tests;
