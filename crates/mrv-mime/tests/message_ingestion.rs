//! Ported from Thunderbird's
//! `mailnews/db/panorama/test/xpcshell/test_messageIngestion.js`: header
//! values come out decoded and NFC-normalized. Inputs are byte strings
//! because several cases are raw 8-bit text, not UTF-8.
#![allow(clippy::unwrap_used)]

use mrv_mime::parse_headers;

/// A message like the test's generator makes: the header under test plus a
/// Content-Type whose charset is `charset` (the JS test writes `undefined`
/// when none is given).
fn message(header: &[u8], value: &[u8], charset: Option<&str>) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(header);
    raw.extend_from_slice(b": ");
    raw.extend_from_slice(value);
    raw.extend_from_slice(b"\r\nContent-Type: text/plain; charset=");
    raw.extend_from_slice(charset.unwrap_or("undefined").as_bytes());
    raw.extend_from_slice(b"\r\n\r\nbody\r\n");
    raw
}

fn sender(from: &[u8], charset: Option<&str>) -> String {
    parse_headers(&message(b"From", from, charset))
        .sender
        .unwrap()
}

fn subject(value: &[u8], charset: Option<&str>) -> String {
    parse_headers(&message(b"Subject", value, charset))
        .subject
        .unwrap()
}

/// `testSender`: (From header, stored sender, Content-Type charset).
const SENDER_CASES: [(&[u8], &str, Option<&str>); 10] = [
    (
        b"John Doe <db@tinderbox.invalid>",
        "John Doe <db@tinderbox.invalid>",
        None,
    ),
    (
        b"\"Doe, John\" <db@tinderbox.invalid>",
        "\"Doe, John\" <db@tinderbox.invalid>",
        None,
    ),
    (
        b"John Doe <db@tinderbox.invalid>, Sally Ann <db@null.invalid>",
        "John Doe <db@tinderbox.invalid>, Sally Ann <db@null.invalid>",
        None,
    ),
    (
        b"=?UTF-8?Q?David_H=C3=A5s=C3=A4ther?= <db@null.invalid>",
        "David H\u{e5}s\u{e4}ther <db@null.invalid>",
        None,
    ),
    // The same name with decomposed characters.
    (
        b"=?UTF-8?Q?David_Ha=CC=8Asa=CC=88ther?= <db@null.invalid>",
        "David H\u{e5}s\u{e4}ther <db@null.invalid>",
        None,
    ),
    (
        "David Håsäther <db@null.invalid>".as_bytes(),
        "David H\u{e5}s\u{e4}ther <db@null.invalid>",
        None,
    ),
    (
        b"\xC2\xAB\xCE\xA0\xCE\x9F\xCE\x9B\xCE\x99\xCE\xA4\xCE\x97\xCE\xA3\xC2\xBB",
        "«ΠΟΛΙΤΗΣ»",
        None,
    ),
    (
        b"John Doe \xF5  <db@null.invalid>",
        "John Doe õ  <db@null.invalid>",
        Some("ISO-8859-1"),
    ),
    (
        b"John Doe \xF5 <db@null.invalid>",
        "John Doe ő <db@null.invalid>",
        Some("ISO-8859-2"),
    ),
    (
        b"=?UTF-8?Q?H=C3=A5s=C3=A4ther=2C_David?= <db@null.invalid>",
        "H\u{e5}s\u{e4}ther, David <db@null.invalid>",
        Some("ISO-8859-2"),
    ),
];

#[test]
fn test_sender() {
    for (from, expected, charset) in SENDER_CASES {
        assert_eq!(
            sender(from, charset),
            expected,
            "From: {}",
            String::from_utf8_lossy(from)
        );
    }
}

#[test]
fn test_recipients() {
    let raw: &[u8] = b"To: =?UTF-8?Q?Chlo=C3=AB's_Caf=C3=A9?= <db@null.invalid>\r\n\
        Cc: Pedro's Pi\xF1ata <db@null.invalid>\r\n\
        Bcc: =?UTF-8?Q?Hidden_Jalapen=CC=83o_<db@null.invalid>?=\r\n\
        Content-Type: text/plain\r\n\r\n";
    let headers = parse_headers(raw);
    assert_eq!(
        headers.recipients.unwrap(),
        "Chlo\u{eb}'s Caf\u{e9} <db@null.invalid>"
    );
    assert_eq!(
        headers.cc_list.unwrap(),
        "Pedro's Pi\u{f1}ata <db@null.invalid>"
    );
    assert_eq!(
        headers.bcc_list.unwrap(),
        "Hidden Jalape\u{f1}o <db@null.invalid>"
    );
}

#[test]
fn test_subject() {
    assert_eq!(
        subject(b"My Hovercraft Full Of Eels", None),
        "My Hovercraft Full Of Eels"
    );
    assert_eq!(
        subject(b"=?UTF-8?Q?The_G=C3=A2teau_for_the_Cha=CC=82teau?=", None),
        "The G\u{e2}teau for the Ch\u{e2}teau"
    );
    assert_eq!(
        subject(b"Cr\xE8me Br\xFBl\xE9e Recipe", None),
        "Cr\u{e8}me Br\u{fb}l\u{e9}e Recipe"
    );
    assert_eq!(
        subject(b"Nau mai ki T\xE2maki Makau Rau", Some("ISO-8859-13")),
        "Nau mai ki T\u{101}maki Makau Rau"
    );
}
