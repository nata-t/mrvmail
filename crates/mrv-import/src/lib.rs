//! Reading mailboxes from other programs: mbox files, `.eml` files, maildir
//! folders and Thunderbird's Local Folders.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod eml;
mod error;
mod importer;
mod job;
mod listing;
mod maildir;
mod mbox;
mod tb_local_folders;

pub use eml::{EmlMessage, eml_files, read_eml};
pub use error::ImportError;
pub use importer::{ImportProgress, ImportReport, ImportSource, NoProgress, ProgressSink, import};
pub use job::{IMPORT_JOB, ImportJobHandler};
pub use maildir::{MaildirMessage, flags_from_file_name, maildir_files, read_maildir_message};
pub use mbox::{MboxMessage, MboxReader, is_from_line, is_really_from_line};
pub use tb_local_folders::{ImportFolder, default_folder, should_ignore_file, walk_local_folders};
