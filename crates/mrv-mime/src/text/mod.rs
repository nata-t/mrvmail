//! Text bodies: charset decoding, format=flowed and plain text to HTML.

mod charset;
mod flowed;
mod html_meta;
mod plain_to_html;

pub use charset::{decode_text_part, lookup as lookup_charset};
pub use flowed::{FlowedParagraph, fixed_lines, unflow};
pub use plain_to_html::plain_to_html;
