//! Message parsing: the header fields the database stores, decoded and
//! normalized the way Thunderbird's `ParseRawMailHeaders` does (decision 0016),
//! and the MIME part tree the reader shows.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod headers;
mod parts;
mod sanitize;
mod subject;
mod text;

pub use headers::{ParsedHeaders, Priority, parse_headers, status_flags, tag_keys};
pub use parts::{
    AttachmentInfo, BodyChoice, CidRefs, MAX_PART_DEPTH, PartId, PartNode, attachment_list,
    build_part_tree, decoded_part, display_name, part_text, select_body,
};
pub use sanitize::{
    CidMap, RemoteResources, SanitizeContext, SanitizedHtml, UrlRewriter, email_policy, filter_css,
    remote_host, sanitize_html,
};
pub use subject::strip_reply_prefixes;
pub use text::{
    FlowedParagraph, decode_text_part, fixed_lines, lookup_charset, plain_to_html, unflow,
};
