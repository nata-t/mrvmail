//! Mbox reading, ported from Thunderbird's `MboxParser`
//! (`TB/mailnews/base/src/MboxMsgInputStream.cpp`).

mod envelope;
mod from_line;
mod lines;
mod reader;
mod unescape;

pub use from_line::{is_from_line, is_really_from_line};
pub use reader::{MboxMessage, MboxReader};
