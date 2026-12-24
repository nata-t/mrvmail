//! Keeping the local `folders` table equal to the server's folder list:
//! plan the difference (`reconcile.rs`), write it (`apply.rs`), then fetch
//! the counts (`counts.rs`).

pub(crate) mod apply;
mod counts;
mod local_folder;
mod reconcile;
mod refresh;
mod sort_order;

pub use apply::{Applied, apply_reconcile};
pub use counts::{fetch_counts, write_counts};
pub use local_folder::LocalFolder;
pub use reconcile::{FolderUpdate, ReconcilePlan, plan_reconcile};
pub use refresh::{RefreshReport, refresh_folders};

#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_tests;
