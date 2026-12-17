//! Serving message content to the webview through `mrv://` (decision 0010):
//! bodies as framed documents, parts and attachments as bytes.

mod body_document;
mod csp;
mod reader_style;
mod response;
mod route;
mod serve;

pub use body_document::{FRAME_HEIGHT_REPORTER, FRAME_SCRIPT, body_document, reporter_hash};
pub use csp::csp_for;
pub use reader_style::reader_style;
pub use response::{BASE_HEADERS, ContentResponse, PART_CSP};
pub use route::{ContentRoute, Theme};
pub use serve::{Content, content_disposition, part_url};
