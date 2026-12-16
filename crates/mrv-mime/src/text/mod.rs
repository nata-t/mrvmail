//! Text bodies: charset decoding, format=flowed and plain text to HTML.

mod charset;
mod html_meta;

pub use charset::{decode_text_part, lookup as lookup_charset};
