//! The mrvmail database: one SQLite file for all metadata (decision 0003).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod db;
mod error;
mod read_pool;
mod repos;
mod store;
mod writer;

pub use db::open_database;
pub use error::StoreError;
pub use read_pool::{READERS, ReadPool, compare_locale, register_locale_collation};
pub use repos::accounts::{AccountKind, NewAccount, find_local_account, insert_account};
pub use repos::folders::{NewFolder, folder_tree, insert_folder, set_folder_counts};
pub use repos::settings::{SettingScope, delete_setting, get_setting, set_setting};
pub use store::Store;
pub use writer::{WriterHandle, spawn_writer};
