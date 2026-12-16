//! Reading one message: its header fields, body choice, attachments and
//! part outline.

mod header_view;
mod message_detail;
mod prefs;

pub use header_view::{addresses, header_view};
pub use prefs::ReaderPrefs;
