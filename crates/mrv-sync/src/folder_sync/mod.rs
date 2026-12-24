//! Keeping the local `folders` table equal to the server's folder list:
//! plan the difference (`reconcile.rs`), write it (`apply.rs`), then fetch
//! the counts (`counts.rs`).

mod local_folder;
mod reconcile;

pub use local_folder::LocalFolder;
pub use reconcile::{FolderUpdate, ReconcilePlan, plan_reconcile};
