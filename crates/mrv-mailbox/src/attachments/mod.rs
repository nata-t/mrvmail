//! Attachments: decoding, safe and unique file names, and the cache the
//! system app opens them from (`AttachmentInfo.sys.mjs`).

mod cache;
mod decode;
mod file_name;
mod risky;
mod unique_names;

pub use cache::{AttachmentCache, CACHE_DIR, MAX_AGE};
pub use decode::{AttachmentContent, decode_attachment, display_name};
pub use file_name::{FALLBACK_NAME, MAX_NAME_BYTES, safe_file_name, split_base_and_extension};
pub use risky::needs_open_confirmation;
pub use unique_names::unique_file_names;
