//! The MIME part tree of a message: part numbers, body choice and
//! attachments, following Thunderbird's libmime and jsmime.

mod part_id;
mod tree;

pub use part_id::PartId;
pub use tree::{MAX_PART_DEPTH, PartNode, build_part_tree};
