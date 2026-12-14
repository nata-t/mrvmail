//! The tables from Thunderbird's `TestStripSubjectReplyPrefixes.cpp` and
//! `test_subject.js`.

use mrv_types::MessageFlags;

use super::*;
use crate::headers::decode::decode_value;
use crate::{parse_headers, status_flags};

fn localized(list: &str) -> Vec<String> {
    list.split(',').map(str::to_owned).collect()
}

#[test]
fn test_strip_subject_reply_prefixes() {
    let localized = localized("SV,ÆØÅ");
    let cases = [
        ("SV: Æblegrød", "Æblegrød", true),
        ("ÆØÅ: Foo bar", "Foo bar", true),
        ("Re[2]: Re: topic", "topic", true),
        ("Re[2: topic", "Re[2: topic", false),
    ];
    for (input, expected, changed) in cases {
        assert_eq!(
            strip_reply_prefixes(input, &localized),
            (expected.to_owned(), changed),
            "{input:?}"
        );
    }
}

/// `test_subject_utilities`: (stored subject, expected, has Re, already
/// decoded). Rows that aren't already decoded go through header decoding
/// first, as a parsed header does.
const UTILITY_CASES: [(&str, &str, bool, bool); 26] = [
    ("Re: topic", "topic", true, false),
    ("Re:topic", "topic", true, false),
    ("Re:", "", true, false),
    ("Re", "Re", false, false),
    ("Re[", "Re[", false, false),
    ("Re[2]", "Re[2]", false, false),
    ("Re[2]:", "", true, false),
    (" \tRe:\t RE:  re: rE:topic  ", "topic  ", true, false),
    ("\x0bRe:\x0btopic", "topic", true, false),
    ("Re[2]: Re(123): topic", "topic", true, false),
    ("Re[]: Re[2): topic", "topic", true, false),
    ("Re[2: topic", "Re[2: topic", false, false),
    ("Re: \u{a0}topic", "\u{a0}topic", true, false),
    ("AW: ÆØÅ: topic", "topic", true, false),
    ("aw: topic", "aw: topic", false, false),
    ("R.: [: topic", "topic", true, false),
    ("Rx: topic", "Rx: topic", false, false),
    ("  topic  ", "  topic  ", false, false),
    ("", "", false, false),
    ("=?UTF-8?Q?Re=3A_topic?=", "topic", true, false),
    ("=?UTF-8?Q?topic?=", "topic", false, false),
    ("Re: =?ISO-8859-1?Q?=C6blegr=F8d?=", "Æblegrød", true, false),
    ("Re: 日本語", "日本語", true, true),
    ("日本語", "日本語", false, true),
    (
        "=?UTF-8?Q?Re=3A_topic?=",
        "=?UTF-8?Q?Re=3A_topic?=",
        false,
        true,
    ),
    (
        "Re: =?UTF-8?Q?Re=3A_topic?=",
        "=?UTF-8?Q?Re=3A_topic?=",
        true,
        true,
    ),
];

#[test]
fn test_subject_utilities() {
    let localized = localized("AW,ÆØÅ,R.,[");
    for (input, expected, has_re, decoded) in UTILITY_CASES {
        let text = if decoded {
            input.to_owned()
        } else {
            decode_value(input.as_bytes(), None)
        };
        assert_eq!(
            strip_reply_prefixes(&text, &localized),
            (expected.to_owned(), has_re),
            "{input:?}"
        );
    }
    let long = format!("=?UTF-8?Q?literal?={}", "日本語".repeat(30));
    assert_eq!(
        strip_reply_prefixes(&long, &localized),
        (long.clone(), false)
    );
}

/// `test_parsed_subjects`: the subject decides `HasRe`, overriding the bit
/// in `X-Mozilla-Status` (0x0010). Ingest combines them the same way.
#[test]
fn test_parsed_subjects() {
    let cases = [
        ("=?UTF-8?Q?Re=3A_topic?=", "0000", "topic", true),
        ("=?UTF-8?Q?topic?=", "0000", "topic", false),
        (
            "Re: =?ISO-8859-1?Q?=C6blegr=F8d?=",
            "0000",
            "Æblegrød",
            true,
        ),
        ("replacement", "0010", "replacement", false),
        ("", "0010", "", false),
    ];
    for (subject, status, expected, has_re) in cases {
        let raw = format!(
            "From: sender@example.invalid\r\nX-Mozilla-Status: {status}\r\nSubject: {subject}\r\n\r\nBody\r\n"
        );
        let headers = parse_headers(raw.as_bytes());
        let (key, stripped) = strip_reply_prefixes(headers.subject.as_deref().unwrap_or(""), &[]);
        let mut flags = status_flags(&headers);
        flags.set(MessageFlags::HAS_RE, stripped);
        assert_eq!(key, expected, "{subject:?}");
        assert_eq!(flags.contains(MessageFlags::HAS_RE), has_re, "{subject:?}");
    }
}

#[test]
fn fwd_is_not_a_reply_prefix() {
    assert_eq!(
        strip_reply_prefixes("Fwd: Re: x", &[]),
        ("Fwd: Re: x".to_owned(), false)
    );
    assert_eq!(
        strip_reply_prefixes("Re: Fwd: x", &[]),
        ("Fwd: x".to_owned(), true)
    );
}
