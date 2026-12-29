//! What the sync status footer shows while a folder syncs.
use serde::{Deserialize, Serialize};

use crate::{AccountId, FolderId};

/// Which part of a folder sync is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SyncStage {
    /// Headers arriving in batches (the first sync of a folder).
    Headers,
    /// Bodies downloading for offline use (9.8).
    Bodies,
}

// ANCHOR: sync_progress
/// One progress report: "Syncing Inbox — 12,400 of 50,000". `total` is 0
/// while it isn't known yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct SyncProgress {
    pub account: AccountId,
    pub folder: FolderId,
    pub stage: SyncStage,
    pub done: u64,
    pub total: u64,
}
// ANCHOR_END: sync_progress
