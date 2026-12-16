//! Ports of Thunderbird's `mail/test/browser/message-reader/`
//! `browser_detectCharset.js` and `browser_untypedTextCteCharset.js`: a whole
//! message goes through `build_part_tree`, `select_body`, `decoded_part` and
//! `decode_text_part`, as the reader does.
#![allow(clippy::unwrap_used)]

use mail_parser::MessageParser;
use mrv_mime::{BodyChoice, build_part_tree, decode_text_part, decoded_part, select_body};

const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-browser"
);

/// The body text the reader would show for a fixture.
fn body_text(name: &str) -> String {
    let raw = std::fs::read(format!("{FIXTURES}/{name}")).unwrap();
    let message = MessageParser::new().parse(&raw).unwrap();
    let tree = build_part_tree(&message);
    let id = match select_body(&tree, false) {
        BodyChoice::Html(id) | BodyChoice::Plain(id) => id,
        BodyChoice::None => panic!("{name} has no body"),
    };
    assert_eq!(id.as_str(), "", "{name}: single-part fixture");
    let bytes = decoded_part(&message, &id).unwrap();
    decode_text_part(&bytes, tree.charset.as_deref(), &tree.content_type)
}

/// `test_noCharset`: no charset declared, so it is detected.
#[test]
fn undeclared_charsets_are_detected() {
    // The expected text is the file decoded as KOI8-U and windows-1252,
    // the charsets Thunderbird's test expects the detector to find.
    let koi8 = body_text("noCharsetKOI8U.eml");
    assert!(koi8.starts_with("Моя семья") && koi8.contains("У меня большая семья"));
    let windows = body_text("noCharsetWindows1252.eml");
    assert!(
        windows.starts_with("Aquí tenemos texto en español:"),
        "{windows}"
    );
}

/// The reference message: `charset=utf8;` is a valid label.
#[test]
fn declared_utf8_label() {
    assert!(body_text("correctEncodingUTF8.eml").contains("メールを簡単に。"));
}

/// `browser_untypedTextCteCharset.js`: `Content-Type: text; charset=…`
/// with quoted-printable still decodes.
#[test]
fn untyped_text_with_cte_and_charset() {
    assert!(
        body_text("untyped_text_with_cte_and_charset.eml").contains("Liebe Grüße aus Österreich")
    );
}
