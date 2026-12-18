//! Ports of Thunderbird's attachment tests: `mailnews/mime/test/unit/`
//! `test_hidden_attachments.js`, `test_text_attachment.js`,
//! `test_message_attachment.js`, `test_attachment_size.js`,
//! `test_badContentType.js` and `test_rfc822_body.js`, and `mail/test/browser/attachment/`
//! `browser_attachmentInAltPart.js` and `browser_unreferencedRelatedPart.js`.
#![allow(clippy::unwrap_used)]

use mail_parser::MessageParser;
use mrv_mime::{
    AttachmentInfo, BodyChoice, CidRefs, PartId, PartNode, attachment_list, build_part_tree,
    select_body,
};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../mrv-testkit/fixtures");

fn tree_of(raw: &[u8]) -> PartNode {
    build_part_tree(&MessageParser::new().parse(raw).unwrap())
}

fn fixture(path: &str) -> Vec<u8> {
    std::fs::read(format!("{FIXTURES}/{path}")).unwrap()
}

/// The attachments the list shows (inline ones hidden), with the `cid:`
/// references of the message's HTML body.
fn listed(raw: &[u8]) -> Vec<AttachmentInfo> {
    let tree = tree_of(raw);
    let parsed = MessageParser::new().parse(raw).unwrap();
    let html: String = parsed.html_bodies().collect();
    attachment_list(&tree, &CidRefs::from_html(&html))
        .into_iter()
        .filter(|a| !a.is_inline)
        .collect()
}

fn names(attachments: &[AttachmentInfo]) -> Vec<&str> {
    attachments.iter().map(|a| a.file_name.as_str()).collect()
}

/// Like `MessageGenerator.makeMessage({ attachments })`: a text/plain body
/// followed by each attachment part, in a multipart/mixed.
fn with_attachments(parts: &[String]) -> Vec<u8> {
    let mut raw = String::from(
        "Subject: test\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
         --b\r\nContent-Type: text/plain\r\n\r\nHello\r\n",
    );
    for part in parts {
        raw.push_str("--b\r\n");
        raw.push_str(part);
        raw.push_str("\r\n");
    }
    raw.push_str("--b--\r\n");
    raw.into_bytes()
}

/// One attachment part. An empty `filename` means none.
fn part(content_type: &str, disposition: &str, filename: &str, body: &str) -> String {
    let name = if filename.is_empty() {
        String::new()
    } else {
        format!("; filename=\"{filename}\"")
    };
    format!(
        "Content-Type: {content_type}\r\nContent-Disposition: {disposition}{name}\r\n\r\n{body}"
    )
}

/// `test_hidden_attachments.js`: (disposition, type, filename, shown).
#[test]
fn hidden_attachments() {
    assert_eq!(listed(&with_attachments(&[])), []);
    let cases = [
        ("attachment", "text/plain", "ubik.txt", true),
        ("attachment", "text/plain", "", true),
        ("attachment", "application/x-ubik", "ubik.ubk", true),
        ("attachment", "application/x-ubik", "", true),
        ("inline", "text/plain", "ubik.txt", true),
        ("inline", "text/plain", "", false),
        ("inline", "application/x-ubik", "ubik.ubk", true),
        ("inline", "application/x-ubik", "", true),
    ];
    for (disposition, content_type, filename, shown) in cases {
        let raw = with_attachments(&[part(content_type, disposition, filename, "attachment")]);
        let list = listed(&raw);
        assert_eq!(
            list.len(),
            usize::from(shown),
            "{disposition} {content_type} {filename:?}"
        );
        if shown && !filename.is_empty() {
            assert_eq!(list[0].file_name, filename);
        }
    }
}

/// `test_text_attachment.js`: a named text attachment is listed, and the
/// body is the first part only.
#[test]
fn text_attachment_is_not_the_body() {
    let raw = with_attachments(&[part(
        "text/plain",
        "inline",
        "test.txt",
        "inline text attachment",
    )]);
    assert_eq!(names(&listed(&raw)), ["test.txt"]);
    let body = select_body(&tree_of(&raw), false);
    assert_eq!(body, BodyChoice::Plain(PartId::parse("1").unwrap()));
}

/// `test_message_attachment.js`: names of attached messages.
#[test]
fn message_attachment_names() {
    let text = part("text/plain", "inline", "test.txt", "inline text attachment");
    let unnamed = "Content-Type: message/rfc822\r\n\r\nFrom: a@x\r\n\r\nno subject\r\n".to_owned();
    let named = "Content-Type: message/rfc822\r\nContent-Disposition: attachment; \
                 filename=\"Attached Message\"\r\n\r\nSubject: fake email\r\n\r\n"
        .to_owned();
    let with_subject = "Content-Type: message/rfc822\r\n\r\n\
                        Subject: =?UTF-8?B?dGVzdFN1YmplY3Q=?=\r\n\r\nbody\r\n"
        .to_owned();
    let html = "<iframe src=&quote;http://www.example.com&quote></iframe>.htm";
    let odd = part(
        "text/html",
        "attachment",
        html,
        "<html><body></body></html>",
    );
    let cases: [(Vec<String>, [&str; 2]); 3] = [
        (
            vec![text.clone(), unnamed],
            ["test.txt", "ForwardedMessage.eml"],
        ),
        (vec![text.clone(), named], ["test.txt", "Attached Message"]),
        // The name is kept as sent; the UI escapes it when it shows it.
        (vec![text, odd], ["test.txt", html]),
    ];
    for (parts, expected) in cases {
        assert_eq!(names(&listed(&with_attachments(&parts))), expected);
    }
    assert_eq!(
        names(&listed(&with_attachments(&[with_subject]))),
        ["testSubject.eml"]
    );
}

/// `test_attachment_size.js`: sizes are of the decoded bytes. The uuencode,
/// yEnc and external-link cases are not ported: `mail-parser` doesn't
/// decode those encodings, and external links belong to feeds (Phase 33).
#[test]
fn attachment_sizes() {
    let text = "Can't make the frug contest, Helen; stomach's upset. I'll fix you, \
                Ubik! Ubik drops you back in the thick of things fast. Taken as \
                directed, Ubik speeds relief to head and stomach. Remember: Ubik is \
                only seconds away. Avoid prolonged use.";
    let plain = with_attachments(&[part("text/plain", "attachment", "ubik.txt", text)]);
    assert_eq!(listed(&plain)[0].size, text.len() as u64);

    let binary = with_attachments(&[part("application/x-ubik", "attachment", "ubik", text)]);
    assert_eq!(listed(&binary)[0].size, text.len() as u64);

    let png = "iVBORw0KGgoAAAANSUhEUgAAAAwAAAAMCAYAAABWdVznAAAABHNCSVQICAgIfAhkiAAAAAlwS\
               FlzAAAN1wAADdcBQiibeAAAABl0RVh0U29mdHdhcmUAd3d3Lmlua3NjYXBlLm9yZ5vuPBoAAA\
               A5SURBVCiRY/z//z8DKYCJJNXkaGBgYGD4D8NQ5zUgiTVAxeBqSLaBkVRPM0KtIhrQ3km0jwe\
               SNQAAlmAY+71EgFoAAAAASUVORK5CYII=";
    let image = format!(
        "Content-Type: image/png\r\nContent-Transfer-Encoding: base64\r\n\
         Content-Disposition: attachment; filename=\"lines.png\"\r\n\r\n{png}"
    );
    assert_eq!(listed(&with_attachments(&[image]))[0].size, 188);

    let message = "Subject: attached\r\n\r\nbody text\r\n";
    let rfc822 = format!("Content-Type: message/rfc822\r\n\r\n{message}");
    let size = listed(&with_attachments(&[rfc822]))[0].size;
    assert!(size.abs_diff(message.len() as u64) <= 2, "{size}");

    // `test_body_attachment`: the whole message is one non-body part.
    let body = format!("Content-Type: application/x-ubik; name=attachment.ubik\r\n\r\n{text}");
    let list = listed(body.as_bytes());
    assert_eq!(names(&list), ["attachment.ubik"]);
    assert_eq!(list[0].size, text.len() as u64);
}

/// `test_badContentType.js`: `=?windows-1252?q?application/pdf` is
/// `application/pdf`.
#[test]
fn bad_content_type_keeps_the_tail() {
    for (declared, expected) in [
        ("image/png", "image/png"),
        ("=?windows-1252?q?application/pdf", "application/pdf"),
    ] {
        let raw = with_attachments(&[part(declared, "attachment", "lines.png", "data")]);
        assert_eq!(listed(&raw)[0].content_type, expected);
    }
}

/// `browser_attachmentInAltPart.js`.
#[test]
fn attachment_inside_alternative_is_listed() {
    let raw = fixture("tb-browser/multipart-alternative-with-attachment.eml");
    assert_eq!(names(&listed(&raw)), ["attachment.txt"]);
    assert_eq!(
        select_body(&tree_of(&raw), false),
        BodyChoice::Plain(PartId::parse("1").unwrap())
    );
}

/// `browser_unreferencedRelatedPart.js`: unreferenced related parts are
/// listed with their sizes; referenced ones marked `attachment` too.
#[test]
fn unreferenced_related_parts_are_listed() {
    let zips = listed(&fixture(
        "tb-browser/multiple_unreferenced_related_parts.eml",
    ));
    assert_eq!(names(&zips), ["dummy1.zip", "dummy2.zip"]);
    assert!(zips.iter().all(|a| a.size == 22));

    let image = listed(&fixture("tb-browser/unreferenced_related_inline_image.eml"));
    assert_eq!(names(&image), ["sample.png"]);
    assert_eq!(image[0].size, 67);

    let apple = listed(&fixture("tb-browser/apple_mail_related_attachments.eml"));
    assert_eq!(names(&apple), ["example.md", "example.sh", "example.py"]);
}

/// `tb-data`: an attachment is listed; an image the HTML shows through
/// `cid:` is inline and hidden; an unnamed part gets `part-<id>.<ext>`.
#[test]
fn tb_data_attachments() {
    assert_eq!(
        names(&listed(&fixture("tb-data/02-plaintext+attachment.eml"))),
        ["attach.png"]
    );
    let embedded = fixture("tb-data/05-HTML+embedded-image.eml");
    assert_eq!(listed(&embedded), []);
    let all = attachment_list(
        &tree_of(&embedded),
        &CidRefs::from_html(
            &MessageParser::new()
                .parse(&embedded)
                .unwrap()
                .html_bodies()
                .collect::<String>(),
        ),
    );
    assert_eq!(all.len(), 1);
    assert!(all[0].is_inline);
    assert_eq!(
        names(&listed(&fixture(
            "tb-data/30-plaintext+(HTML+embedded-image)+attachment.eml"
        ))),
        ["attach2.png"]
    );

    let unnamed = with_attachments(&[part("application/pdf", "attachment", "", "%PDF")]);
    assert_eq!(names(&listed(&unnamed)), ["part-2.pdf"]);
}

/// `test_rfc822_body.js` with `mail.inline_attachments` on (the default):
/// a message whose whole body is a message lists that message, plus the
/// inner message's own attachment when it has one.
#[test]
fn rfc822_body() {
    let outer = |inner: &str| {
        format!("Subject: outer\r\nContent-Type: message/rfc822\r\n\r\n{inner}").into_bytes()
    };
    let plain = "Subject: inner\r\nContent-Type: text/plain\r\n\r\nHi\r\n";
    assert_eq!(listed(&outer(plain)).len(), 1);
    let inner = String::from_utf8(with_attachments(&[part(
        "text/plain",
        "attachment",
        "attachment.txt",
        "I'm an attachment!",
    )]))
    .unwrap();
    let both = listed(&outer(&inner));
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(names(&both).contains(&"attachment.txt"), "{both:?}");
}
