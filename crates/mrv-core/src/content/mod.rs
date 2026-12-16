//! Serving message content to the webview through `mrv://` (decision 0010):
//! bodies as framed documents, parts and attachments as bytes.

mod response;
mod route;
mod serve;

pub use response::{BASE_HEADERS, ContentResponse, PART_CSP};
pub use route::{ContentRoute, Theme};
pub use serve::Content;
