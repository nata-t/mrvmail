//! Which folders a poll tick probes (10.2.2). Every folder Phase 9 keeps in
//! sync is probed, in its sync order (Inbox first), except the one held in
//! IDLE; the folder open in the UI is also probed on its own, shorter
//! interval. Thunderbird's `check_all_folders_for_new` (off by default) is
//! not copied: one `STATUS` per folder is cheap, and every folder is synced
//! anyway.
use mrv_types::FolderId;

use crate::SyncFolder;

/// What made the poll loop wake up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollTick {
    /// The account's interval (`server.check_every_minutes`) or "check now".
    All,
    /// The open folder's interval (`sync.visible_folder_interval_s`).
    Visible,
}

/// The facts besides the folder list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollTargetInput {
    pub tick: PollTick,
    /// The folder the IDLE loop watches; it needs no probe.
    pub idle_folder: Option<FolderId>,
    /// The folder open in the UI, if it belongs to this account.
    pub visible_folder: Option<FolderId>,
}

// ANCHOR: folders_to_probe
/// The folders to probe, in the order of `folders` (the sync order).
#[must_use]
pub fn folders_to_probe(folders: &[SyncFolder], input: PollTargetInput) -> Vec<FolderId> {
    let watched = |id: FolderId| Some(id) == input.idle_folder;
    let wanted = |id: FolderId| match input.tick {
        PollTick::All => true,
        PollTick::Visible => Some(id) == input.visible_folder,
    };
    folders
        .iter()
        .map(|folder| folder.id)
        .filter(|&id| wanted(id) && !watched(id))
        .collect()
}
// ANCHOR_END: folders_to_probe

#[cfg(test)]
#[path = "poll_targets_tests.rs"]
mod tests;
