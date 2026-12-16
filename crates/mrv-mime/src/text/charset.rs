use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, UTF_8};

use super::html_meta::meta_charset;

/// Labels Thunderbird accepts that the WHATWG list doesn't
/// (`TB/mailnews/mime/test/unit/test_jsmime_charset.js` uses `cp932`).
const EXTRA_LABELS: [(&str, &str); 4] = [
    ("cp932", "shift_jis"),
    ("cp936", "gbk"),
    ("cp949", "euc-kr"),
    ("cp950", "big5"),
];

// ANCHOR: decode_text_part
/// Decodes the body of a text part, choosing the charset in the order of
/// Thunderbird's `MimeInlineText_initializeCharset` (`mimetext.cpp`):
///
/// 1. the declared `charset`, if it names an encoding;
/// 2. UTF-8 for `text/calendar`, which defaults to it (RFC 5545);
/// 3. for HTML, a `<meta charset>` in the document;
/// 4. otherwise `chardetng`'s guess, as `MIME_detect_charset` does.
///
/// A `<meta>` charset overrides a guess but never a declared charset.
#[must_use]
pub fn decode_text_part(bytes: &[u8], declared: Option<&str>, content_type: &str) -> String {
    let encoding = declared
        .and_then(lookup)
        .or_else(|| (content_type == "text/calendar").then_some(UTF_8))
        .or_else(|| {
            (content_type == "text/html")
                .then(|| meta_charset(bytes))
                .flatten()
        })
        .unwrap_or_else(|| guess(bytes));
    let (text, _, _) = encoding.decode(bytes);
    text.into_owned()
}
// ANCHOR_END: decode_text_part

/// The encoding a charset label names: the WHATWG labels `encoding_rs`
/// knows, plus Thunderbird's extra aliases.
#[must_use]
pub fn lookup(label: &str) -> Option<&'static Encoding> {
    let label = label.trim().trim_matches('"');
    let alias = EXTRA_LABELS
        .iter()
        .find(|(extra, _)| extra.eq_ignore_ascii_case(label))
        .map_or(label, |(_, standard)| *standard);
    Encoding::for_label(alias.as_bytes())
}

/// `MIME_detect_charset` (`comi18n.cpp`): Gecko's detector, which is
/// `chardetng`, with UTF-8 allowed.
fn guess(bytes: &[u8]) -> &'static Encoding {
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Allow);
    detector.feed(bytes, true);
    detector.guess(None, Utf8Detection::Allow)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `test_jsmime_charset.js`, for bodies: 8-bit text in a declared
    /// charset, and `Shift_JIS` under its `cp932` alias.
    #[test]
    fn declared_charsets() {
        assert_eq!(
            decode_text_part(b"\xC2\xA31", Some("ISO-8859-2"), "text/plain"),
            "\u{00C2}\u{0141}1"
        );
        assert_eq!(
            decode_text_part(b"\xA31", Some("ISO-8859-2"), "text/plain"),
            "\u{0141}1"
        );
        assert_eq!(
            decode_text_part(b"\xC21", Some("ISO-8859-1"), "text/plain"),
            "\u{00C2}1"
        );
        let sjis =
            b"\x82\xb1\x82\xb1\x82\xc9\x96\x7b\x95\xb6\x82\xaa\x82\xab\x82\xdc\x82\xb7\x81\x42";
        for label in ["shift_jis", "cp932", "\"Shift_JIS\""] {
            assert_eq!(
                decode_text_part(sjis, Some(label), "text/plain"),
                "ここに本文がきます。"
            );
        }
    }

    #[test]
    fn unknown_or_missing_charsets_are_guessed() {
        let latin = "Grüße aus Österreich".as_bytes();
        assert_eq!(
            decode_text_part(latin, Some("NotARealCharset"), "text/plain"),
            "Grüße aus Österreich"
        );
        let windows = b"Gr\xfc\xdfe aus \xd6sterreich";
        assert_eq!(
            decode_text_part(windows, None, "text/plain"),
            "Grüße aus Österreich"
        );
    }

    #[test]
    fn calendar_defaults_to_utf8() {
        let ics = "SUMMARY:Café".as_bytes();
        assert_eq!(decode_text_part(ics, None, "text/calendar"), "SUMMARY:Café");
    }

    #[test]
    fn meta_charset_beats_a_guess_but_not_a_declaration() {
        let html = b"<html><head><meta charset=\"iso-8859-7\"></head><body>\xe1\xe2</body></html>";
        assert!(decode_text_part(html, None, "text/html").contains("αβ"));
        let declared = decode_text_part(html, Some("iso-8859-1"), "text/html");
        assert!(declared.contains("\u{e1}\u{e2}"));
    }
}
