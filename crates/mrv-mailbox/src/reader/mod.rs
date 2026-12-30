//! Reading one message: its header fields, body choice, attachments and
//! part outline.

mod body;
mod content;
mod header_view;
mod message_detail;
mod prefs;
mod remote_summary;
mod stored_header;
mod thread_detail;

pub use content::PartBytes;
pub use header_view::{addresses, header_view};
pub use prefs::ReaderPrefs;
