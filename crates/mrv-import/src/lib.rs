//! Reading mailboxes from other programs: mbox files, `.eml` files, maildir
//! folders and Thunderbird's Local Folders.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod error;
mod mbox;

pub use error::ImportError;
pub use mbox::{MboxMessage, MboxReader, is_from_line, is_really_from_line};
