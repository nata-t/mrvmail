//! The steps every incremental strategy shares: dropping vanished UIDs,
//! applying flag changes, fetching new headers, and recording where the
//! folder stands. Each step is one writer transaction.
use std::sync::Arc;

use mrv_store::{
    FolderSyncState, Store, apply_server_flags, delete_messages, flags_by_uid, get_sync_state,
    orphaned_messages, recount_folder, remove_uids, replace_keywords, set_location_modseq,
    upsert_sync_state,
};
use mrv_types::{FlagUpdate, FolderId, SelectInfo, UidSet};

use super::initial_sync::{BatchTarget, fetch_batch};
use super::{SyncContext, SyncFolder, SyncStrategy};
use crate::{MailBackend, SyncError, SyncEvents};

/// What an incremental sync did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementalReport {
    pub strategy: SyncStrategy,
    /// Messages removed because the server expunged them.
    pub vanished: u64,
    /// Messages whose flags or keywords changed.
    pub flags_changed: u64,
    /// New messages fetched.
    pub added: u64,
    /// The server's UIDVALIDITY no longer matches: nothing was written, and
    /// the folder needs a reset (9.6) followed by an initial sync.
    pub uid_validity_changed: Option<u32>,
    /// The folder answered `[NOMODSEQ]`: it was marked for the plain path.
    pub condstore_broken: bool,
}

impl IncrementalReport {
    pub(crate) fn new(strategy: SyncStrategy) -> Self {
        Self {
            strategy,
            vanished: 0,
            flags_changed: 0,
            added: 0,
            uid_validity_changed: None,
            condstore_broken: false,
        }
    }
}

/// The stored state an incremental sync starts from.
pub(crate) async fn stored_state(
    store: &Arc<Store>,
    folder: FolderId,
) -> Result<FolderSyncState, SyncError> {
    let state = store
        .readers()
        .read(move |conn| get_sync_state(conn, folder))
        .await?;
    state
        .filter(|state| state.uid_validity.is_some())
        .ok_or(SyncError::NoSyncState(folder))
}

// ANCHOR: apply_vanished
/// Removes the folder's locations for `uids`; a message left in no folder
/// is deleted (its blob stays for garbage collection). Emits
/// `messages_removed` and `folder_counts_changed`.
pub(crate) async fn apply_vanished(
    store: &Arc<Store>,
    folder: &SyncFolder,
    uids: UidSet,
    events: &dyn SyncEvents,
) -> Result<u64, SyncError> {
    if uids.is_empty() {
        return Ok(0);
    }
    let folder_id = folder.id;
    let removed = store
        .writer()
        .write(move |tx| {
            let unlinked = remove_uids(tx, folder_id, &uids)?;
            let orphans = orphaned_messages(tx, &unlinked)?;
            delete_messages(tx, &orphans)?;
            recount_folder(tx, folder_id)?;
            Ok(orphans)
        })
        .await?;
    events.messages_removed(&removed);
    events.folder_counts_changed(&[folder.id]);
    Ok(removed.len() as u64)
}
// ANCHOR_END: apply_vanished

// ANCHOR: apply_flag_updates
/// Applies the server's flags and keywords to the messages we know, where
/// the update's MODSEQ is newer than the stored one (or neither has one).
/// Emits `messages_changed` and `folder_counts_changed`.
pub(crate) async fn apply_flag_updates(
    store: &Arc<Store>,
    folder: &SyncFolder,
    updates: Vec<FlagUpdate>,
    events: &dyn SyncEvents,
) -> Result<u64, SyncError> {
    if updates.is_empty() {
        return Ok(0);
    }
    let folder_id = folder.id;
    let changed = store
        .writer()
        .write(move |tx| {
            let uids: UidSet = updates.iter().map(|update| update.uid).collect();
            let local = flags_by_uid(tx, folder_id, &uids)?;
            let mut changed = Vec::new();
            for update in &updates {
                let Some(known) = local.iter().find(|row| row.uid == update.uid) else {
                    continue;
                };
                if !is_newer(update.modseq, known.modseq) {
                    continue;
                }
                let flags = apply_server_flags(tx, known.message_id, update.flags)?;
                let keywords = replace_keywords(tx, known.message_id, &update.keywords)?;
                if let Some(modseq) = update.modseq {
                    set_location_modseq(tx, folder_id, update.uid, modseq)?;
                }
                if flags || keywords {
                    changed.push(known.message_id);
                }
            }
            recount_folder(tx, folder_id)?;
            Ok(changed)
        })
        .await?;
    if !changed.is_empty() {
        events.messages_changed(&changed);
        events.folder_counts_changed(&[folder.id]);
    }
    Ok(changed.len() as u64)
}
// ANCHOR_END: apply_flag_updates

/// Without MODSEQ every update is news; with it, only a higher one.
fn is_newer(update: Option<u64>, stored: Option<u64>) -> bool {
    match (update, stored) {
        (Some(update), Some(stored)) => update > stored,
        _ => true,
    }
}

/// Headers for UIDs the folder doesn't have yet, newest first.
pub(crate) async fn fetch_new(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    cx: &mut SyncContext<'_>,
    target: &BatchTarget<'_>,
) -> Result<u64, SyncError> {
    let size = usize::try_from(cx.sizes.current)
        .unwrap_or(usize::MAX)
        .max(1);
    let mut added = 0;
    for batch in target.uids.chunks_descending(size) {
        let piece = BatchTarget {
            folder: target.folder,
            uids: &batch,
            arrival: target.arrival,
        };
        added += fetch_batch(backend, store, cx, &piece).await?;
    }
    Ok(added)
}

/// Records the folder's new position: `uid_next` is kept when the server
/// left it out, `highest_modseq` follows the server, the error clears.
pub(crate) async fn record_position(
    store: &Arc<Store>,
    mut state: FolderSyncState,
    selected: &SelectInfo,
) -> Result<(), SyncError> {
    state.uid_next = selected.uid_next.or(state.uid_next);
    state.highest_modseq = selected.highest_modseq.or(state.highest_modseq);
    state.last_sync_at = Some(mrv_mailbox::unix_now());
    state.last_error = None;
    store
        .writer()
        .write(move |tx| upsert_sync_state(tx, &state))
        .await?;
    Ok(())
}
