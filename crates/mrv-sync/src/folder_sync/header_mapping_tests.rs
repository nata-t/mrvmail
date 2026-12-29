use mrv_mailbox::PrepareContext;
use mrv_store::BodyState;
use mrv_types::{BodyPart, Envelope, EnvelopeAddress, FetchedHeader, MessageFlags};

use super::*;

fn address(name: Option<&str>, email: &str) -> EnvelopeAddress {
    let (mailbox, host) = email.split_once('@').unwrap();
    EnvelopeAddress {
        name: name.map(str::to_owned),
        mailbox: Some(mailbox.to_owned()),
        host: Some(host.to_owned()),
    }
}

fn part(id: &str, mime: &str, filename: Option<&str>, children: Vec<BodyPart>) -> BodyPart {
    BodyPart {
        part_id: id.into(),
        mime_type: mime.into(),
        filename: filename.map(str::to_owned),
        disposition: filename.map(|_| "attachment".to_owned()),
        size: Some(10),
        children,
        ..BodyPart::default()
    }
}

fn text(id: &str) -> BodyPart {
    part(id, "text/plain", None, vec![])
}

fn fetched() -> FetchedHeader {
    FetchedHeader {
        uid: 7,
        modseq: Some(99),
        flags: MessageFlags::READ | MessageFlags::NEW,
        keywords: vec!["$label1".into()],
        internal_date: Some(1_700_000_000),
        size: Some(2_048),
        envelope: Some(Envelope {
            date: Some("Mon, 01 Jan 2024 10:00:00 +0000".into()),
            subject: Some("Re: =?utf-8?q?Caf=C3=A9?=".into()),
            from: vec![address(Some("=?utf-8?q?Ren=C3=A9?="), "rene@example.org")],
            to: vec![
                address(None, "bob@example.org"),
                address(Some("Cy"), "cy@example.org"),
            ],
            in_reply_to: Some("<parent@example.org>".into()),
            message_id: Some("<child@example.org>".into()),
            ..Envelope::default()
        }),
        header_fields: b"References: <root@example.org> <parent@example.org>\r\n\
X-Priority: 1 (Highest)\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n"
            .to_vec(),
        body_structure: Some(text("1")),
    }
}

fn prepared() -> PreparedMessage {
    to_prepared(fetched(), &PrepareContext::default())
}

#[test]
fn ids_and_dates_come_from_the_envelope_and_the_fields() {
    let prepared = prepared();
    let ids = (prepared.rfc_message_id.as_deref(), prepared.references);
    let expected = (
        Some("child@example.org"),
        vec![
            "root@example.org".to_owned(),
            "parent@example.org".to_owned(),
        ],
    );
    assert_eq!(ids, expected);
    assert_eq!(prepared.date, 1_704_103_200, "the ENVELOPE date wins");
}

#[test]
fn subjects_and_names_are_decoded() {
    let prepared = prepared();
    let subject = (prepared.subject.as_deref(), prepared.subject_key.as_str());
    assert_eq!(subject, (Some("Re: Café"), "Café"));
    assert_eq!(prepared.sender_name.as_deref(), Some("René"));
    let recipients = prepared.recipients.as_deref();
    assert_eq!(recipients, Some("bob@example.org, Cy <cy@example.org>"));
}

#[test]
fn server_flags_are_kept_and_runtime_bits_dropped() {
    let prepared = prepared();
    assert_eq!(prepared.flags, MessageFlags::READ | MessageFlags::HAS_RE);
    assert_eq!(prepared.keywords, vec!["$label1"]);
}

#[test]
fn sizes_priority_and_body_state_come_through() {
    let prepared = prepared();
    assert_eq!(prepared.priority, Some(6), "nsMsgPriority::highest");
    assert_eq!(prepared.size, 2_048);
    let body = (
        prepared.body_state,
        prepared.blob_hash,
        prepared.has_attachments,
    );
    assert_eq!(body, (BodyState::Headers, None, false));
}

// test_missingDateUsesReceived.js, with INTERNALDATE in the place of the
// Received header we don't fetch.
#[test]
fn a_message_without_a_date_uses_the_internal_date() {
    let mut header = fetched();
    header.envelope.as_mut().unwrap().date = None;
    let prepared = to_prepared(header, &PrepareContext::default());
    assert_eq!(prepared.date, 1_700_000_000);
    let mut header = fetched();
    header.envelope.as_mut().unwrap().date = None;
    header.internal_date = None;
    let ctx = PrepareContext {
        received_at: 5,
        ..PrepareContext::default()
    };
    assert_eq!(to_prepared(header, &ctx).date, 5, "then the sync time");
}

#[test]
fn fetched_fields_are_not_repeated_from_the_envelope() {
    let mut header = fetched();
    header.header_fields = b"In-Reply-To: <other@example.org>\r\n".to_vec();
    let prepared = to_prepared(header, &PrepareContext::default());
    assert_eq!(
        prepared.references,
        vec!["other@example.org"],
        "the fetched line wins"
    );
}

fn expect_attachments(structure: BodyPart, expected: bool) {
    let mut header = fetched();
    let mime = structure.mime_type.clone();
    header.body_structure = Some(structure);
    let prepared = to_prepared(header, &PrepareContext::default());
    assert_eq!(prepared.has_attachments, expected, "{mime}");
}

// BuildAttachmentList: a named non-body part is listed; alternatives and
// an unnamed inline image are not; a forwarded message is.
#[test]
fn attachments_follow_the_phase_5_rules_over_bodystructure() {
    let pdf = part("2", "application/pdf", Some("q.pdf"), vec![]);
    expect_attachments(
        part("", "multipart/mixed", None, vec![text("1"), pdf]),
        true,
    );
    let html = part("2", "text/html", None, vec![]);
    expect_attachments(
        part("", "multipart/alternative", None, vec![text("1"), html]),
        false,
    );
    let image = part("2", "image/png", None, vec![]);
    let html = part("1", "text/html", None, vec![]);
    expect_attachments(
        part("", "multipart/related", None, vec![html, image]),
        false,
    );
    let forwarded = part("2", "message/rfc822", None, vec![text("2.1")]);
    expect_attachments(
        part("", "multipart/mixed", None, vec![text("1"), forwarded]),
        true,
    );
}
