//! The difference between the local folders and a complete server listing
//! (`FolderDatabase::Reconcile` in Panorama, keyed by the full remote path
//! instead of per parent). A pure function: the caller runs it only after
//! a listing that finished, so a failed or cut-off discovery never deletes
//! anything (`test_imapOutOfStepResponse.js`). Decision 0026.
use std::collections::HashMap;

use mrv_types::{FolderFlags, FolderId, RemoteFolder};
use unicode_normalization::UnicodeNormalization;

use super::LocalFolder;

/// A local folder the server still has, with what it now looks like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderUpdate {
    pub id: FolderId,
    pub remote: RemoteFolder,
}

/// What to write so the local tree matches the server.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReconcilePlan {
    /// Server folders with no local row, in the server's order.
    pub inserts: Vec<RemoteFolder>,
    /// Local rows whose flags, subscription, delimiter, parent or name
    /// changed on the server.
    pub updates: Vec<FolderUpdate>,
    /// Local rows the server no longer lists.
    pub deletes: Vec<FolderId>,
}

/// Flags the client owns: the server never sets or clears them. `Virtual`
/// marks saved searches, the rest are per-folder choices (favorite, check
/// for new mail, offline) and view state. Everything else, special-use roles
/// included, follows the server; user-chosen roles are applied to the
/// listing first (`RoleChoices`, as `mLockedFlags` keeps them in
/// `SetBoxFlags`).
const CLIENT_FLAGS: FolderFlags = FolderFlags::VIRTUAL
    .union(FolderFlags::FAVORITE)
    .union(FolderFlags::CHECK_NEW)
    .union(FolderFlags::OFFLINE)
    .union(FolderFlags::OFFLINE_EVENTS)
    .union(FolderFlags::ELIDED);

// ANCHOR: plan_reconcile
/// Inserts what the server has and we don't, updates what both have,
/// deletes what only we have. Paths compare in NFC, so a name the server
/// sends decomposed still matches the row we stored (the normalization Panorama leaves open).
/// `Virtual` and local-only folders are never deleted.
#[must_use]
pub fn plan_reconcile(local: &[LocalFolder], remote: &[RemoteFolder]) -> ReconcilePlan {
    let mut by_path: HashMap<String, &LocalFolder> = local
        .iter()
        .filter_map(|folder| Some((nfc(folder.remote_path.as_deref()?), folder)))
        .collect();
    let mut plan = ReconcilePlan::default();
    for folder in remote {
        match by_path.remove(&nfc(&folder.remote_path)) {
            None => plan.inserts.push(folder.clone()),
            Some(existing) => {
                let merged = merged_flags(existing.flags, folder.flags);
                if differs(existing, folder, merged) {
                    let mut remote = folder.clone();
                    remote.flags = merged;
                    plan.updates.push(FolderUpdate {
                        id: existing.id,
                        remote,
                    });
                }
            }
        }
    }
    let mut gone: Vec<&LocalFolder> = by_path
        .into_values()
        .filter(|folder| !folder.flags.contains(FolderFlags::VIRTUAL))
        .collect();
    gone.sort_by_key(|folder| folder.id);
    plan.deletes = gone.into_iter().map(|folder| folder.id).collect();
    plan
}
// ANCHOR_END: plan_reconcile

/// The server's flags, plus whatever the client set on the row.
fn merged_flags(local: FolderFlags, remote: FolderFlags) -> FolderFlags {
    (local & CLIENT_FLAGS) | (remote - CLIENT_FLAGS)
}

/// Whether anything the row stores about the server changed. A changed
/// parent shows up as a changed path, so it never reaches this check; the
/// name is compared in NFC like the path.
fn differs(local: &LocalFolder, remote: &RemoteFolder, flags: FolderFlags) -> bool {
    local.flags != flags
        || local.subscribed != remote.subscribed
        || local.delimiter != remote.delimiter
        || nfc(&local.name) != nfc(&remote.name)
}

fn nfc(path: &str) -> String {
    path.nfc().collect()
}

#[cfg(test)]
#[path = "reconcile_tests.rs"]
mod tests;
