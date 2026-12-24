//! Keeping the local `folders` table equal to the server's folder list
//! (`reconcile.rs`, `apply.rs`, `counts.rs`), and from Phase 9 the messages
//! inside each folder, starting with the choice of strategy (`strategy.rs`).

pub(crate) mod apply;
mod counts;
mod local_folder;
mod reconcile;
mod refresh;
mod sort_order;
mod strategy;

pub use apply::{Applied, apply_reconcile};
pub use counts::{fetch_counts, write_counts};
pub use local_folder::LocalFolder;
pub use reconcile::{FolderUpdate, ReconcilePlan, plan_reconcile};
pub use refresh::{RefreshReport, refresh_folders};
pub use strategy::{FolderSyncSettings, SyncStrategy, choose_strategy};

#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_tests;
