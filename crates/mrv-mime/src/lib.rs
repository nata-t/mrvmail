//! Message parsing: the header fields the database stores, decoded and
//! normalized the way Thunderbird's `ParseRawMailHeaders` does (decision 0016),
//! and the MIME part tree the reader shows.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod headers;
mod parts;
mod subject;

pub use headers::{ParsedHeaders, Priority, parse_headers, status_flags, tag_keys};
pub use parts::{BodyChoice, MAX_PART_DEPTH, PartId, PartNode, build_part_tree, select_body};
pub use subject::strip_reply_prefixes;
