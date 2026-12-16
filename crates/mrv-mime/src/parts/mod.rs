//! The MIME part tree of a message: part numbers, body choice and
//! attachments, following Thunderbird's libmime and jsmime.

mod attachments;
mod body_select;
mod cid_refs;
mod lookup;
mod part_id;
mod tree;

pub use attachments::{AttachmentInfo, attachment_list, display_name};
pub use body_select::{BodyChoice, select_body};
pub use cid_refs::CidRefs;
pub(crate) use cid_refs::percent_decode;
pub use lookup::{decoded_part, part_text};
pub use part_id::PartId;
pub use tree::{MAX_PART_DEPTH, PartNode, build_part_tree};

/// Whether parts of this type hold a whole message (libmime's
/// `mimeMessageClass`: `rfc822`, `global` and `news`).
pub(crate) fn is_message(content_type: &str) -> bool {
    matches!(
        content_type,
        "message/rfc822" | "message/global" | "message/news"
    )
}
