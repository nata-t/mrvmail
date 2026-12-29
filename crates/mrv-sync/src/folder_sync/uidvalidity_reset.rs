//! A folder whose UIDVALIDITY changed: every stored UID is void, so the
//! local copy is replaced. Thunderbird backs up and recreates the summary
//! file (`nsImapMailFolder::HandleUidInvalidation`); here it is one
//! transaction, and the initial sync that follows refills the folder.
use std::sync::Arc;

use mrv_store::{
    FolderSyncState, Store, delete_messages, orphaned_messages, recount_folder,
    remove_all_locations, upsert_sync_state,
};
use mrv_types::{FolderId, MessageId};

use crate::{SyncError, SyncEvents};

/// What a reset removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResetReport {
    /// Locations dropped: every message the folder held.
    pub unlinked: u64,
    /// Messages deleted because this was their only folder.
    pub deleted: u64,
}

// ANCHOR: reset_folder
/// Drops the folder's locations, deletes the messages left with none
/// (blobs stay for garbage collection), forgets the sync state except the
/// new UIDVALIDITY, and recounts, all in one transaction. Emits
/// `messages_removed` and `folder_counts_changed`. The caller runs
/// `initial_sync` next, which stores the new UIDs; a message that is still
/// on the server comes back as a new row with the same thread.
///
/// # Errors
///
/// [`SyncError::Store`] if a write fails; then nothing changed.
pub async fn reset_folder(
    store: &Arc<Store>,
    folder: FolderId,
    new_uid_validity: u32,
    events: &dyn SyncEvents,
) -> Result<ResetReport, SyncError> {
    // TODO(phase-11.7.3): drop or remap pending ops for the folder.
    let (unlinked, deleted): (u64, Vec<MessageId>) = store
        .writer()
        .write(move |tx| {
            let unlinked = remove_all_locations(tx, folder)?;
            let orphans = orphaned_messages(tx, &unlinked)?;
            delete_messages(tx, &orphans)?;
            let mut state = FolderSyncState::empty(folder);
            state.uid_validity = Some(new_uid_validity);
            upsert_sync_state(tx, &state)?;
            recount_folder(tx, folder)?;
            Ok((unlinked.len() as u64, orphans))
        })
        .await?;
    if !deleted.is_empty() {
        events.messages_removed(&deleted);
    }
    events.folder_counts_changed(&[folder]);
    Ok(ResetReport {
        unlinked,
        deleted: deleted.len() as u64,
    })
}
// ANCHOR_END: reset_folder
