//! Message parsing: the header fields the database stores, decoded and
//! normalized the way Thunderbird's `ParseRawMailHeaders` does (decision 0016).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod headers;
mod subject;

pub use headers::{ParsedHeaders, Priority, parse_headers, status_flags, tag_keys};
pub use subject::strip_reply_prefixes;
