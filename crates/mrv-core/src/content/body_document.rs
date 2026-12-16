use std::sync::LazyLock;

use base64::Engine;
use mrv_mime::SanitizedHtml;
use sha2::{Digest, Sha256};

use super::{Theme, reader_style};

// ANCHOR: reporter_hash
/// The height reporter, run inside the frame (decision 0010). Its exact
/// text is hashed into every body's CSP.
pub const FRAME_HEIGHT_REPORTER: &str = include_str!("frame_height_reporter.js");

/// Base64 SHA-256 of [`FRAME_HEIGHT_REPORTER`], as CSP's `'sha256-…'`
/// wants it; computed once.
static REPORTER_HASH: LazyLock<String> = LazyLock::new(|| {
    base64::engine::general_purpose::STANDARD.encode(Sha256::digest(FRAME_HEIGHT_REPORTER))
});

/// The reporter's hash for the CSP.
#[must_use]
pub fn reporter_hash() -> &'static str {
    &REPORTER_HASH
}
// ANCHOR_END: reporter_hash

// ANCHOR: body_document
/// The document the message frame loads: a doctype, UTF-8, the reader
/// stylesheet for the theme, the sanitized body, and last the height
/// reporter, the only script the CSP allows.
#[must_use]
pub fn body_document(body: &SanitizedHtml, theme: Theme) -> String {
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\">\
         <style>{style}</style></head>\n<body>{body}<script>{script}</script></body></html>\n",
        style = reader_style(theme),
        body = body.html,
        script = FRAME_HEIGHT_REPORTER,
    )
}
// ANCHOR_END: body_document

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_and_html_documents() {
        let plain = SanitizedHtml {
            html: "<div class=\"mrv-plain\">Hi<br><blockquote type=\"cite\">quoted<br></blockquote></div>".into(),
            remote: mrv_mime::RemoteResources::default(),
        };
        insta::assert_snapshot!("plain_light", body_document(&plain, Theme::Light));
        let html = SanitizedHtml {
            html: "<p style=\"color:red\">Hello</p>".into(),
            remote: mrv_mime::RemoteResources::default(),
        };
        insta::assert_snapshot!("html_dark", body_document(&html, Theme::Dark));
    }
}
