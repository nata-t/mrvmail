//! Every case from Thunderbird's
//! `mailnews/db/msgdb/test/unit/test_references_parsing.js`.

use super::*;

const CASES: [(&str, &[&str]); 25] = [
    // An empty string is not a reference.
    ("", &[]),
    // Well-formed.
    ("<abc@def>", &["abc@def"]),
    (
        "<up@down> <left@right> <ying@yang>",
        &["up@down", "left@right", "ying@yang"],
    ),
    // Whitespace.
    ("    ", &[]),
    ("   <left@space>", &["left@space"]),
    ("<space@right>   ", &["space@right"]),
    ("   <space@space>   ", &["space@space"]),
    ("\t<tab@tab>\t", &["tab@tab"]),
    ("<a@b>\n\t<tab@newline.n>", &["a@b", "tab@newline.n"]),
    ("<a@b>\r\t<tab@newline.r>", &["a@b", "tab@newline.r"]),
    ("<a@b>\n\t<tab@newline.nr>", &["a@b", "tab@newline.nr"]),
    (
        "<a@1>\n<a@2> <a@3>\t <a@4>\n  <a@5>\r\t<a@6>\r\n <a@7>\r\n\t ",
        &["a@1", "a@2", "a@3", "a@4", "a@5", "a@6", "a@7"],
    ),
    // Old-school IDs without brackets.
    ("i am a stupid message-id", &["i am a stupid message-id"]),
    ("  those were spaces!", &["those were spaces!"]),
    (
        "  seriously\n who does this?",
        &["seriously\n who does this?"],
    ),
    // Text around a well-formed ID.
    ("<z@1a> was an awesome message!", &["z@1a"]),
    ("   <z@1b> was an awesomer message!", &["z@1b"]),
    ("I can't get enough of <z@2a>", &["z@2a"]),
    ("   nor of I can enough get <z@2b>   ", &["z@2b"]),
    ("let's talk about <z@3a> shall we", &["z@3a"]),
    (
        "and then let us speak of <z@3b> and its\n many points",
        &["z@3b"],
    ),
    // Things that look malicious.
    (" 4 < 5", &["4 < 5"]),
    (" 6 > 3", &["6 > 3"]),
    ("  look ma!\n newlines!", &["look ma!\n newlines!"]),
    // Not in Thunderbird's table: a lone `<` is skipped in the bare fallback.
    ("<unclosed@id", &["unclosed@id"]),
];

#[test]
fn test_references_parsing() {
    for (input, expected) in CASES {
        assert_eq!(
            parse_identification_fields(input),
            expected,
            "input {input:?}"
        );
    }
}
