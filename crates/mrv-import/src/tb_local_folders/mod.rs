//! Thunderbird's "Local Folders" (or any mbox-per-folder profile directory,
//! such as an IMAP account's offline store).

mod default_folders;
mod ignore;
mod walk;

pub use default_folders::default_folder;
pub use ignore::should_ignore_file;
pub use walk::{ImportFolder, walk_local_folders};
