//! Where a folder's IMAP sync stands (`folder_sync_state`) and the UID view
//! of `message_locations`, which is the per-folder UID and flag cache that
//! Thunderbird keeps in `nsImapFlagAndUidState` (simplified: the table is
//! the cache).
mod folder_sync_state_repo;
mod locations_repo;
mod prefetch_repo;

pub use folder_sync_state_repo::{
    FolderSyncState, clear_sync_state, get_sync_state, record_sync_error, upsert_sync_state,
};
pub use locations_repo::{
    LocationFlags, flags_by_uid, headers_missing_snippet, known_uids, remove_all_locations,
    remove_uids, set_location_modseq, uid_count,
};
pub use prefetch_repo::{HeaderOnlyRow, headers_without_body};

#[cfg(test)]
#[path = "sync_state_tests.rs"]
mod tests;
