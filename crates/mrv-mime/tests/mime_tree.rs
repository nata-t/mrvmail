//! Ported from Thunderbird's `mailnews/mime/jsmime/test/unit/test_mime_tree.js`
//! (part numbers) and `mailnews/mime/test/unit/test_mime_recursion.js`
//! (nesting is bounded). The messages are jsmime's own test data, copied to
//! `mrv-testkit/fixtures/jsmime/`.
#![allow(clippy::unwrap_used)]

use mail_parser::MessageParser;
use mrv_mime::{MAX_PART_DEPTH, PartNode, build_part_tree};

const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/jsmime"
);

fn tree_of(raw: &[u8]) -> PartNode {
    build_part_tree(&MessageParser::new().parse(raw).unwrap())
}

fn fixture(name: &str) -> PartNode {
    tree_of(&std::fs::read(format!("{FIXTURES}/{name}")).unwrap())
}

/// Every part number, in document order.
fn all_ids(node: &PartNode) -> Vec<String> {
    let mut ids = vec![node.id.to_string()];
    ids.extend(node.children.iter().flat_map(all_ids));
    ids
}

/// The numbers of the parts with no children: the parts jsmime hands body
/// data for (`deliverPartData`) in the "Body tests" and "Torture tests".
fn leaf_ids(node: &PartNode) -> Vec<String> {
    if node.children.is_empty() {
        return vec![node.id.to_string()];
    }
    node.children.iter().flat_map(leaf_ids).collect()
}

/// "Multiparts get headers": the parts of `multipart-complex1`.
#[test]
fn multiparts_get_numbered() {
    let tree = fixture("multipart-complex1");
    assert_eq!(all_ids(&tree), ["", "1", "2", "3", "3.1", "4", "5"]);
    assert_eq!(tree.content_type, "multipart/mixed");
    assert_eq!(tree.children[2].content_type, "multipart/related");
    assert_eq!(tree.children[2].children[0].content_type, "text/html");
    // Part 5 has no Content-Type, so it is text/plain.
    assert_eq!(tree.children[4].content_type, "text/plain");
}

/// "Body tests": the leaf parts of each message.
#[test]
fn body_parts_have_the_jsmime_numbers() {
    let cases: [(&str, &[&str]); 6] = [
        ("basic1", &[""]),
        ("multipart1", &["1"]),
        ("multipart2", &["1"]),
        ("multipart-complex1", &["1", "2", "3.1", "4", "5"]),
        ("multipart-complex2", &["1.1.1.1", "2", "3"]),
        ("multipartmalt-detach", &["1", "2.1", "2.2", "2.3", "3"]),
    ];
    for (name, expected) in cases {
        assert_eq!(leaf_ids(&fixture(name)), expected, "{name}");
    }
}

/// "Nested messages" and "Nested message headers": `message/rfc822`,
/// `message/global` and `message/news` bodies are numbered with `$`.
#[test]
fn nested_message_bodies_get_a_dollar() {
    let tree = fixture("message-encoded");
    assert_eq!(all_ids(&tree), ["", "1", "1$", "2", "2$", "3", "3$"]);
    let types: Vec<&str> = tree
        .children
        .iter()
        .map(|c| c.content_type.as_str())
        .collect();
    assert_eq!(types, ["message/rfc822", "message/global", "message/news"]);
    for message in &tree.children {
        assert_eq!(message.children[0].content_type, "text/plain");
    }
}

/// "Torture regular body": the leaves of `mime-torture`, down to
/// `12$.3$.4$`.
#[test]
fn torture_message_numbers() {
    let expected = [
        "1",
        "2$.1",
        "2$.2.1",
        "2$.3",
        "3$",
        "4",
        "5",
        "6$.1.1",
        "6$.1.2",
        "6$.2.1",
        "6$.2.2",
        "6$.2.3",
        "6$.2.4",
        "6$.3",
        "7$.1",
        "7$.2",
        "7$.3",
        "8$.1",
        "8$.2",
        "9$",
        "10",
        "11$.1",
        "11$.2",
        "12$.1",
        "12$.2",
        "12$.3$.1",
        "12$.3$.2.1",
        "12$.3$.2.2",
        "12$.3$.3",
        "12$.3$.4$",
    ];
    assert_eq!(leaf_ids(&fixture("mime-torture")), expected);
}

/// "LF-based messages": bare LF line endings number the same.
#[test]
fn lf_line_endings_number_the_same() {
    let crlf = std::fs::read(format!("{FIXTURES}/multipart-complex1")).unwrap();
    let text = String::from_utf8(crlf).unwrap().replace("\r\n", "\n");
    assert_eq!(
        leaf_ids(&tree_of(text.as_bytes())),
        ["1", "2", "3.1", "4", "5"]
    );
}

const MARKER: &str = "Hello World";
const MULTIPART_TYPES: [&str; 5] = ["mixed", "alternative", "related", "digest", "parallel"];

/// `makeNestedRfc822Message`: `depth` message/rfc822 layers around a
/// text/plain message.
fn nested_rfc822(depth: usize) -> String {
    let mut message = format!("Subject: inner\r\nContent-Type: text/plain\r\n\r\n{MARKER}");
    for i in 0..depth {
        message = format!("Subject: layer {i}\r\nContent-Type: message/rfc822\r\n\r\n{message}");
    }
    message
}

/// `makeNestedMultipartMessage`: `depth` multiparts around a text/plain part.
fn nested_multipart(depth: usize) -> String {
    let mut part = format!("Content-Type: text/plain; charset=UTF-8\r\n\r\n{MARKER}");
    for i in (0..depth).rev() {
        let subtype = MULTIPART_TYPES[i % MULTIPART_TYPES.len()];
        part = format!(
            "Content-Type: multipart/{subtype}; boundary=\"b-{i}\"\r\n\r\n--b-{i}\r\n{part}\r\n--b-{i}--\r\n"
        );
    }
    format!("Subject: nested multipart\r\nMIME-Version: 1.0\r\n{part}")
}

/// The deepest leaf: (depth, content type).
fn deepest_leaf(node: &PartNode) -> (usize, String) {
    node.children
        .iter()
        .map(|child| {
            let (depth, ct) = deepest_leaf(child);
            (depth + 1, ct)
        })
        .max_by_key(|(depth, _)| *depth)
        .unwrap_or_else(|| (0, node.content_type.clone()))
}

/// `test_accepted_depth_*_decodes`: 50 levels reach the inner text part.
#[test]
fn accepted_depth_reaches_the_inner_part() {
    let rfc822 = tree_of(nested_rfc822(50).as_bytes());
    assert_eq!(deepest_leaf(&rfc822), (50, "text/plain".to_owned()));
    assert_eq!(leaf_ids(&rfc822), ["$".repeat(50)]);

    let multipart = tree_of(nested_multipart(50).as_bytes());
    assert_eq!(deepest_leaf(&multipart), (50, "text/plain".to_owned()));
}

/// `test_deeply_nested_*_does_not_decode`: 1000 levels stop at the cap and
/// never reach the inner text part.
#[test]
fn excessive_depth_stops_at_the_cap() {
    for raw in [nested_rfc822(1000), nested_multipart(1000)] {
        let (depth, content_type) = deepest_leaf(&tree_of(raw.as_bytes()));
        assert!(depth <= MAX_PART_DEPTH, "depth {depth}");
        assert_ne!(content_type, "text/plain");
    }
}
