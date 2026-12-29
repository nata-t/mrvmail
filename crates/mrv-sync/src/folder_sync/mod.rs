//! Keeping the local `folders` table equal to the server's folder list
//! (`reconcile.rs`, `apply.rs`, `counts.rs`), and from Phase 9 the messages
//! inside each folder, starting with the choice of strategy (`strategy.rs`).

pub(crate) mod apply;
mod condstore_sync;
mod counts;
mod header_mapping;
mod incremental;
mod initial_sync;
mod local_folder;
mod mark_new;
mod plain_sync;
mod qresync_sync;
mod reconcile;
mod refresh;
mod snippets;
mod sort_order;
mod strategy;
mod sync_folder;
mod uidvalidity_reset;

pub use apply::{Applied, apply_reconcile};
pub use condstore_sync::condstore_sync;
pub use counts::{fetch_counts, write_counts};
pub(crate) use header_mapping::part_node;
pub use header_mapping::to_prepared;
pub use incremental::IncrementalReport;
pub use initial_sync::{InitialSyncReport, SyncContext, SyncFolder, initial_sync};
pub use local_folder::LocalFolder;
pub use mrv_types::AdaptiveSize;
pub use plain_sync::plain_sync;
pub use qresync_sync::{CONDSTORE_BROKEN, qresync_sync};
pub use reconcile::{FolderUpdate, ReconcilePlan, plan_reconcile};
pub use refresh::{RefreshReport, reconcile_tree, refresh_folders};
pub use snippets::{
    BackendSource, PREVIEW_BATCH, PREVIEW_BYTES, SNIPPETS_JOB, SnippetsJob, fill_snippets,
};
pub use strategy::{FolderSyncSettings, SyncStrategy, choose_strategy};
pub use sync_folder::{FolderSyncStats, sync_folder};
pub use uidvalidity_reset::{ResetReport, reset_folder};

#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_tests;

#[cfg(test)]
#[path = "initial_sync_tests.rs"]
pub(crate) mod initial_sync_tests;

#[cfg(test)]
#[path = "qresync_sync_tests.rs"]
mod qresync_sync_tests;

#[cfg(test)]
#[path = "sync_rig_tests.rs"]
pub(crate) mod sync_rig;

#[cfg(test)]
#[path = "condstore_sync_tests.rs"]
mod condstore_sync_tests;

#[cfg(test)]
#[path = "plain_sync_tests.rs"]
mod plain_sync_tests;

#[cfg(test)]
#[path = "uidvalidity_reset_tests.rs"]
mod uidvalidity_reset_tests;
