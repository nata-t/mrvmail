use imap_codec::ResponseCodec;
use imap_codec::decode::Decoder;
use imap_codec::imap_types::core::Vec1;
use imap_codec::imap_types::fetch::{MessageDataItemName, Part, Section};

use super::fetch::fetch_line;
use crate::fake_imap::model::FakeMessage;

const SIMPLE: &str = "From: Ann Example <ann@mrv.test>\r\nTo: bob@mrv.test\r\nSubject: Hi there\r\n\
Date: Mon, 2 Mar 2026 10:00:00 +0000\r\nMessage-ID: <1@mrv.test>\r\n\r\nhello\r\nworld\r\n";

const MIXED: &str = "From: ann@mrv.test\r\nSubject: Parts\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b1\"\r\n\r\npreamble\r\n--b1\r\n\
Content-Type: text/plain; charset=utf-8\r\n\r\nthe text\r\n--b1\r\n\
Content-Type: application/pdf; name=\"a.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\
Content-Disposition: attachment; filename=\"a.pdf\"\r\n\r\nJVBERi0=\r\n--b1\r\n\
Content-Type: message/rfc822\r\n\r\nSubject: Inner\r\nFrom: cy@mrv.test\r\n\r\ninner body\r\n--b1--\r\n";

fn fetch(raw: &str, names: &[MessageDataItemName<'static>]) -> Vec<u8> {
    let mut message = FakeMessage::new(raw);
    message.uid = 1;
    let mut line = fetch_line(1, &message, names, false);
    line.extend_from_slice(b"\r\n");
    line
}

/// The client's codec must read what the fake writes.
fn decodes(line: &[u8]) -> String {
    let (rest, response) = ResponseCodec::default().decode(line).unwrap();
    assert_eq!(rest, b"");
    format!("{response:?}")
}

fn part(numbers: &[u32]) -> Part {
    let numbers: Vec<_> = numbers
        .iter()
        .map(|&n| std::num::NonZeroU32::new(n).unwrap())
        .collect();
    Part(Vec1::try_from(numbers).unwrap())
}

fn body(section: Section<'static>) -> MessageDataItemName<'static> {
    MessageDataItemName::BodyExt {
        section: Some(section),
        partial: None,
        peek: true,
    }
}

#[test]
fn the_envelope_has_raw_fields_and_split_addresses() {
    let line = fetch(SIMPLE, &[MessageDataItemName::Envelope]);
    let text = String::from_utf8(line.clone()).unwrap();
    assert!(text.starts_with(
        "* 1 FETCH (ENVELOPE (\"Mon, 2 Mar 2026 10:00:00 +0000\" \"Hi there\" ((\"Ann Example\" NIL \"ann\" \"mrv.test\"))"
    ));
    // Sender and Reply-To default to From; no Cc or Bcc.
    assert!(text.contains("((NIL NIL \"bob\" \"mrv.test\")) NIL NIL NIL \"<1@mrv.test>\"))"));
    decodes(&line);
}

#[test]
fn a_single_part_text_body_counts_its_lines() {
    let line = fetch(
        SIMPLE,
        &[
            MessageDataItemName::Body,
            MessageDataItemName::BodyStructure,
        ],
    );
    let text = String::from_utf8(line.clone()).unwrap();
    assert!(
        text.contains("BODY (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"us-ascii\") NIL NIL \"7BIT\" 14 2)")
    );
    assert!(text.contains("BODYSTRUCTURE (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"us-ascii\") NIL NIL \"7BIT\" 14 2 NIL NIL NIL NIL)"));
    decodes(&line);
}

#[test]
fn a_multipart_structure_nests_parts_and_messages() {
    let line = fetch(MIXED, &[MessageDataItemName::BodyStructure]);
    let text = decodes(&line);
    assert!(text.contains("Mixed") || text.contains("MIXED"), "{text}");
    let raw = String::from_utf8(line).unwrap();
    assert!(raw.contains("(\"APPLICATION\" \"PDF\" (\"NAME\" \"a.pdf\") NIL NIL \"BASE64\" 8 NIL (\"ATTACHMENT\" (\"FILENAME\" \"a.pdf\")) NIL NIL)"));
    assert!(raw.contains("(\"MESSAGE\" \"RFC822\" NIL NIL NIL \"7BIT\""));
    assert!(raw.contains(" \"MIXED\" (\"BOUNDARY\" \"b1\") NIL NIL NIL)"));
}

#[test]
fn part_sections_follow_rfc_3501_numbering() {
    let cases: [(Section<'static>, &str); 5] = [
        (Section::Part(part(&[1])), "BODY[1] {8}\r\nthe text"),
        (Section::Mime(part(&[2])), "BODY[2.MIME] {"),
        (
            Section::Header(Some(part(&[3]))),
            "BODY[3.HEADER] {37}\r\nSubject: Inner\r\nFrom: cy@mrv.test\r\n\r\n",
        ),
        (Section::Part(part(&[3, 1])), "BODY[3.1] {10}\r\ninner body"),
        (
            Section::Text(Some(part(&[3]))),
            "BODY[3.TEXT] {10}\r\ninner body",
        ),
    ];
    for (section, expected) in cases {
        let line = fetch(MIXED, &[body(section)]);
        assert!(
            String::from_utf8_lossy(&line).contains(expected),
            "{}",
            String::from_utf8_lossy(&line)
        );
        decodes(&line);
    }
    let simple = fetch(SIMPLE, &[body(Section::Part(part(&[1])))]);
    assert!(String::from_utf8_lossy(&simple).contains("BODY[1] {14}\r\nhello\r\nworld\r\n"));
}

#[test]
fn a_missing_part_is_left_out() {
    let line = fetch(
        SIMPLE,
        &[MessageDataItemName::Uid, body(Section::Part(part(&[2])))],
    );
    assert_eq!(line, b"* 1 FETCH (UID 1)\r\n");
}
