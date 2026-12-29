//! Probing folders with `STATUS` (10.2.3): one cheap command per folder
//! (or one LIST-STATUS for all) says whether a sync is needed, as
//! `mail.imap.use_status_for_biff` does in Thunderbird.
use std::sync::Arc;

use mrv_store::{FolderSyncState, Store, get_sync_state};
use mrv_types::{AccountId, FolderId};

use crate::folder_sync::{LocalFolder, write_counts};
use crate::supervisor::SyncPass;
use crate::{FolderStatus, MailBackend, SyncError, SyncFolder};

// ANCHOR: status_changed
/// Whether `status` says the folder moved on since its last sync: never
/// synced or last failed, a new UIDVALIDITY or UIDNEXT, a new HIGHESTMODSEQ
/// (flags changed, with CONDSTORE), or other counts than the stored ones
/// (an expunge or a message read elsewhere, without CONDSTORE).
#[must_use]
pub fn status_changed(
    state: Option<&FolderSyncState>,
    local: &LocalFolder,
    status: &FolderStatus,
) -> bool {
    let Some(state) = state.filter(|s| s.last_sync_at.is_some() && s.last_error.is_none()) else {
        return true;
    };
    let new_validity = status.uid_validity.is_some() && status.uid_validity != state.uid_validity;
    let new_uids = status.uid_next.is_none() || status.uid_next != state.uid_next;
    let new_modseq =
        status.highest_modseq.is_some() && status.highest_modseq != state.highest_modseq;
    let new_counts = status.messages != local.total_count || status.unseen != local.unread_count;
    new_validity || new_uids || new_modseq || new_counts
}
// ANCHOR_END: status_changed

/// Probes `targets`, writes the counts the server reported (the sidebar
/// shows them at once), and returns the folders that need a sync. A folder
/// the server won't report is skipped; the next folder refresh finds out
/// whether it is gone.
///
/// # Errors
///
/// Connection and store errors.
pub(crate) async fn probe(
    backend: &dyn MailBackend,
    pass: &SyncPass<'_>,
    targets: Vec<SyncFolder>,
) -> Result<Vec<SyncFolder>, SyncError> {
    let paths: Vec<String> = targets.iter().map(|f| f.path.clone()).collect();
    let reported = backend.folder_statuses(&paths).await?;
    let ids: Vec<FolderId> = targets.iter().map(|f| f.id).collect();
    let (locals, synced) = load_known(pass.store, pass.account, ids).await?;
    let mut counts = Vec::new();
    let mut changed = Vec::new();
    for folder in targets {
        let Some((_, status)) = reported.iter().find(|(path, _)| *path == folder.path) else {
            continue;
        };
        let local = locals.iter().find(|l| l.id == folder.id);
        let state = synced
            .iter()
            .find(|(id, _)| *id == folder.id)
            .and_then(|(_, s)| s.as_ref());
        counts.push((folder.id, *status));
        if local.is_none_or(|local| status_changed(state, local, status)) {
            changed.push(folder);
        }
    }
    let written = pass
        .store
        .writer()
        .write(move |tx| write_counts(tx, &locals, &counts))
        .await?;
    if !written.is_empty() {
        pass.events.folder_counts_changed(&written);
    }
    Ok(changed)
}

type Known = (Vec<LocalFolder>, Vec<(FolderId, Option<FolderSyncState>)>);

/// The account's folder rows and the sync state of each probed folder.
async fn load_known(
    store: &Arc<Store>,
    account: AccountId,
    ids: Vec<FolderId>,
) -> Result<Known, SyncError> {
    let known = store
        .readers()
        .read(move |conn| {
            let locals = LocalFolder::load_all(conn, account)?;
            let states = ids
                .iter()
                .map(|&id| Ok((id, get_sync_state(conn, id)?)))
                .collect::<Result<Vec<_>, mrv_store::StoreError>>()?;
            Ok((locals, states))
        })
        .await?;
    Ok(known)
}

#[cfg(test)]
#[path = "status_probe_tests.rs"]
mod tests;
