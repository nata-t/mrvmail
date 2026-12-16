//! Body choice on Thunderbird's `mailnews/test/data/` messages (copied to
//! `mrv-testkit/fixtures/tb-data/`), plus ports of
//! `mailnews/mime/test/unit/test_multipart_related_start.js` and the
//! `multipart/alternative` priorities of `mimemalt.cpp`.
#![allow(clippy::unwrap_used)]

use mail_parser::MessageParser;
use mrv_mime::{BodyChoice, PartId, PartNode, build_part_tree, select_body};

const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

fn tree_of(raw: &[u8]) -> PartNode {
    build_part_tree(&MessageParser::new().parse(raw).unwrap())
}

fn html(id: &str) -> BodyChoice {
    BodyChoice::Html(PartId::parse(id).unwrap())
}

fn plain(id: &str) -> BodyChoice {
    BodyChoice::Plain(PartId::parse(id).unwrap())
}

/// The ten shapes each series (01–10, 11–20, 21–30) repeats, by
/// `(number - 1) % 10`: the body normally and with `prefer_plaintext`.
fn expected(shape: usize) -> (BodyChoice, BodyChoice) {
    match shape {
        0 => (plain(""), plain("")),
        1 => (plain("1"), plain("1")),
        2 => (html(""), html("")),
        3 | 4 => (html("1"), html("1")),
        5 => (html("2"), plain("1")),
        6 => (html("2.1"), plain("1")),
        7 => (html("1.2"), plain("1.1")),
        8 => (html("1.1"), html("1.1")),
        _ => (html("1.2.1"), plain("1.1")),
    }
}

#[test]
fn tb_data_bodies() {
    let mut checked = 0;
    for entry in std::fs::read_dir(TB_DATA).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let Some(number) = name.get(..2).and_then(|n| n.parse::<usize>().ok()) else {
            continue;
        };
        let tree = tree_of(&std::fs::read(format!("{TB_DATA}/{name}")).unwrap());
        let (normal, prefer_plain) = expected((number - 1) % 10);
        assert_eq!(select_body(&tree, false), normal, "{name}");
        assert_eq!(select_body(&tree, true), prefer_plain, "{name} (plain)");
        checked += 1;
    }
    assert_eq!(checked, 31);
}

/// A `multipart/related` with two parts and the given `start` parameter.
fn related(first: (&str, &str), second: (&str, &str), start: Option<&str>) -> PartNode {
    let start = start.map_or_default(|s| format!("; start=\"{s}\""));
    let part = |(ct, cid): (&str, &str)| {
        format!("Content-Type: {ct}\r\nContent-ID: <{cid}>\r\n\r\nbody {cid}\r\n")
    };
    let raw = format!(
        "Subject: related\r\nContent-Type: multipart/related; boundary=\"b\"{start}\r\n\r\n\
         --b\r\n{}--b\r\n{}--b--\r\n",
        part(first),
        part(second)
    );
    tree_of(raw.as_bytes())
}

/// `test_start_param_with_angle_brackets`.
#[test]
fn start_parameter_with_angle_brackets() {
    let tree = related(
        ("text/html", "root-part@test.invalid"),
        ("image/png", "image-part@test.invalid"),
        Some("<root-part@test.invalid>"),
    );
    assert_eq!(select_body(&tree, false), html("1"));
}

/// `test_start_param_non_first_root`: the root is the second part.
#[test]
fn start_parameter_names_a_later_part() {
    let tree = related(
        ("image/png", "image-part@test.invalid"),
        ("text/html", "html-body@test.invalid"),
        Some("<html-body@test.invalid>"),
    );
    assert_eq!(select_body(&tree, false), html("2"));
}

#[test]
fn related_without_start_uses_the_first_part() {
    let tree = related(("text/html", "a@x"), ("image/png", "b@x"), None);
    assert_eq!(select_body(&tree, false), html("1"));
    let unknown = related(("text/html", "a@x"), ("image/png", "b@x"), Some("<nope@x>"));
    assert_eq!(select_body(&unknown, false), html("1"));
}

fn alternative(types: &[&str]) -> PartNode {
    let mut parts = String::new();
    for ct in types {
        parts.push_str("--b\r\nContent-Type: ");
        parts.push_str(ct);
        parts.push_str("\r\n\r\nx\r\n");
    }
    let raw =
        format!("Content-Type: multipart/alternative; boundary=\"b\"\r\n\r\n{parts}--b--\r\n");
    tree_of(raw.as_bytes())
}

#[test]
fn alternative_takes_the_last_of_the_highest_priority() {
    // Two HTML versions: the last wins (RFC 2046, "last format").
    assert_eq!(
        select_body(&alternative(&["text/html", "text/html"]), false),
        html("2")
    );
    // HTML beats plain text even when plain text comes last.
    assert_eq!(
        select_body(&alternative(&["text/html", "text/plain"]), false),
        html("1")
    );
    // An image is displayable but loses to any text.
    assert_eq!(
        select_body(&alternative(&["text/plain", "image/png"]), false),
        plain("1")
    );
    // With prefer_plaintext an image is never chosen, and plain text wins.
    assert_eq!(
        select_body(&alternative(&["text/plain", "text/html"]), true),
        plain("1")
    );
    // Parts we can't show never win over plain text.
    let calendar = alternative(&["text/plain", "text/calendar"]);
    assert_eq!(select_body(&calendar, false), plain("1"));
    let pdf = alternative(&["application/pdf"]);
    assert_eq!(select_body(&pdf, false), BodyChoice::None);
}

#[test]
fn attachments_and_nested_messages_are_not_bodies() {
    let raw = "Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
               --b\r\nContent-Type: text/plain\r\nContent-Disposition: attachment\r\n\r\nx\r\n\
               --b\r\nContent-Type: message/rfc822\r\n\r\nSubject: inner\r\n\r\nhi\r\n--b--\r\n";
    assert_eq!(
        select_body(&tree_of(raw.as_bytes()), false),
        BodyChoice::None
    );
    // A message whose whole body is a message is read through.
    let outer = "Content-Type: message/rfc822\r\n\r\nSubject: inner\r\n\r\nhi\r\n";
    assert_eq!(select_body(&tree_of(outer.as_bytes()), false), plain("$"));
}
