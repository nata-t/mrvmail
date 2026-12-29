//! Messages inside a selected mailbox (Phase 9): headers in batches, the
//! flag mapping, and later flags by MODSEQ, bodies and parts. Everything
//! here speaks protocol; the sync engine decides what to do with it.
mod fetch_body;
mod fetch_flags;
mod fetch_headers;
mod fetch_part;
mod fetch_previews;
mod fetched_item;
mod flags;
mod search;
mod select;
mod structure;

pub use fetch_body::fetch_message;
pub use fetch_flags::fetch_flags;
pub use fetch_headers::{HEADER_FIELDS, fetch_headers};
pub use fetch_part::fetch_part;
pub use fetch_previews::{Preview, fetch_previews};
pub(crate) use fetched_item::fetched_header;
pub use flags::{flags_from_imap, flags_to_imap};
pub use search::search_all_uids;
pub use select::select_mailbox;

#[cfg(test)]
#[path = "fetch_headers_tests.rs"]
mod fetch_headers_tests;

#[cfg(test)]
#[path = "fetch_body_tests.rs"]
mod fetch_body_tests;
