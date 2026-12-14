use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, UTF_8};
use unicode_normalization::UnicodeNormalization;

use super::rfc2047::decode_encoded_words;

// ANCHOR: decode_value
/// Turns a raw header value into the text the database stores:
///
/// 1. Raw bytes are UTF-8 if they are valid UTF-8; otherwise the message's
///    Content-Type `charset`; otherwise `chardetng`'s guess, the detector
///    Thunderbird's `MIME_detect_charset` uses.
/// 2. RFC 2047 encoded words are decoded.
/// 3. The result is NFC-normalized, so `a` + combining ring and `å` match.
#[must_use]
pub fn decode_value(raw: &[u8], charset: Option<&str>) -> String {
    let text = raw_to_text(raw, charset);
    decode_encoded_words(&text).nfc().collect()
}
// ANCHOR_END: decode_value

fn raw_to_text(raw: &[u8], charset: Option<&str>) -> String {
    if let Ok(text) = std::str::from_utf8(raw) {
        return text.to_owned();
    }
    let declared = charset
        .and_then(|label| Encoding::for_label(label.trim().as_bytes()))
        .filter(|encoding| *encoding != UTF_8);
    let encoding = declared.unwrap_or_else(|| guess(raw));
    let (text, _) = encoding.decode_without_bom_handling(raw);
    text.into_owned()
}

fn guess(raw: &[u8]) -> &'static Encoding {
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Allow);
    detector.feed(raw, true);
    detector.guess(None, Utf8Detection::Deny)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_utf8_wins_over_the_declared_charset() {
        assert_eq!(
            decode_value("Håsäther".as_bytes(), Some("ISO-8859-2")),
            "Håsäther"
        );
    }

    #[test]
    fn raw_bytes_use_the_declared_charset() {
        assert_eq!(decode_value(b"\xF5", Some("ISO-8859-1")), "õ");
        assert_eq!(decode_value(b"\xF5", Some("ISO-8859-2")), "ő");
    }

    #[test]
    fn undeclared_raw_bytes_are_guessed() {
        assert_eq!(decode_value(b"Cr\xE8me Br\xFBl\xE9e", None), "Crème Brûlée");
    }

    #[test]
    fn a_bad_label_falls_back_to_guessing() {
        assert_eq!(decode_value(b"Cr\xE8me", Some("undefined")), "Crème");
    }

    #[test]
    fn output_is_nfc() {
        assert_eq!(decode_value("a\u{30a}".as_bytes(), None), "\u{e5}");
    }
}
