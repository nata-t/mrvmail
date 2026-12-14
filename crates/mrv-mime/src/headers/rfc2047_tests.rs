use super::*;

#[test]
fn plain_text_is_borrowed() {
    assert!(matches!(
        decode_encoded_words("plain"),
        Cow::Borrowed("plain")
    ));
}

#[test]
fn decodes_q_and_b_words() {
    assert_eq!(
        decode_encoded_words("=?UTF-8?Q?Caf=C3=A9_au_lait?="),
        "Café au lait"
    );
    assert_eq!(decode_encoded_words("=?utf-8?b?Q2Fmw6k=?="), "Café");
    assert_eq!(decode_encoded_words("=?ISO-8859-1?Q?Cr=E8me?="), "Crème");
}

#[test]
fn space_between_words_is_dropped_but_not_around_text() {
    assert_eq!(decode_encoded_words("=?UTF-8?Q?a?= =?UTF-8?Q?b?="), "ab");
    assert_eq!(decode_encoded_words("x =?UTF-8?Q?a?= y"), "x a y");
    assert_eq!(
        decode_encoded_words("=?UTF-8?Q?a?= and =?UTF-8?Q?b?="),
        "a and b"
    );
}

#[test]
fn broken_or_unknown_words_stay_as_written() {
    for text in [
        "=?nonsense?Q?x?=",
        "=?UTF-8?X?x?=",
        "=?UTF-8?Q?=ZZ?=",
        "=?UTF-8?Q?a b?=",
        "=?UTF-8?Q?open",
    ] {
        assert_eq!(decode_encoded_words(text), text);
    }
}

#[test]
fn a_language_suffix_is_ignored() {
    assert_eq!(decode_encoded_words("=?UTF-8*en?Q?hi?="), "hi");
}
