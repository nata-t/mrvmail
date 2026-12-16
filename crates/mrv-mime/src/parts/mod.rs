//! The MIME part tree of a message: part numbers, body choice and
//! attachments, following Thunderbird's libmime and jsmime.

mod body_select;
mod part_id;
mod tree;

pub use body_select::{BodyChoice, select_body};
pub use part_id::PartId;
pub use tree::{MAX_PART_DEPTH, PartNode, build_part_tree};
