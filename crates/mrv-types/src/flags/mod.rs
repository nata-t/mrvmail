//! Thunderbird's message and folder flag bits, with the same values, so a
//! Thunderbird `X-Mozilla-Status` header or folder flag reads without mapping.

mod folder_flags;
mod message_flags;

pub use folder_flags::FolderFlags;
pub use message_flags::MessageFlags;
