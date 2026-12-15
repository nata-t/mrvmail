use std::io;

use mail_builder::MessageBuilder;
use mail_builder::headers::content_type::ContentType;
use mail_builder::mime::{BodyPart, MimePart};

use super::charsets::{Charset, encode};
use super::people::Person;
use super::threads::Planned;

const SENTENCES: [&str; 6] = [
    "Thanks for sending this over.",
    "I have looked at the numbers and they mostly add up.",
    "Can we talk about it on Thursday?",
    "Attached is the latest version, with your comments in.",
    "Let me know if anything is missing.",
    "See you next week.",
];

/// How one message is dressed, decided by the generator's random stream.
#[derive(Debug, Clone, Copy, Default)]
pub struct Dress {
    pub html_only: bool,
    pub attachment: bool,
    /// Some for the non-UTF-8 messages.
    pub charset: Option<&'static Charset>,
}

/// The corpus's Message-IDs: unique per message and seed.
#[must_use]
pub fn message_id(id: u32, seed: u64) -> String {
    format!("{id}.{seed}@corpus.mrvmail.test")
}

fn body_text(id: u32) -> String {
    let start = id as usize % SENTENCES.len();
    (0..3)
        .map(|i| SENTENCES[(start + i) % SENTENCES.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

/// The body part: HTML, legacy-charset text, or plain UTF-8 text.
fn body_part(m: &Planned, dress: Dress) -> MimePart<'static> {
    let text = body_text(m.id);
    if dress.html_only {
        return MimePart::new(
            "text/html",
            format!("<html><body><p>{text}</p></body></html>"),
        );
    }
    match dress.charset {
        Some(charset) => MimePart::new(
            ContentType::new("text/plain").attribute("charset", charset.label),
            BodyPart::Binary(encode(charset).into()),
        )
        .transfer_encoding("8bit"),
        None => MimePart::new("text/plain", text),
    }
}

// ANCHOR: build_message
/// One message's bytes. Everything mail-builder would otherwise make up (the
/// date, the Message-ID, MIME boundaries) is given, so the same seed writes
/// the same bytes.
///
/// # Errors
///
/// If the message can't be serialized (mail-builder writes to a `Vec`, so in
/// practice it can't fail).
pub fn build_message(
    m: &Planned,
    people: &[Person],
    dress: Dress,
    seed: u64,
) -> io::Result<Vec<u8>> {
    let person = |i: usize| people.get(i).map(|p| (p.name.clone(), p.address.clone()));
    let mut body = body_part(m, dress);
    if dress.attachment {
        let report = format!("Report {} for thread {}\n", m.id, m.thread).into_bytes();
        let attached = MimePart::new("text/csv", BodyPart::Binary(report.into()))
            .attachment(format!("report-{}.csv", m.id));
        let boundary = format!("mixed-{}-{seed}", m.id);
        body = MimePart::new(
            ContentType::new("multipart/mixed").attribute("boundary", boundary),
            vec![body, attached],
        );
    }
    let mut message = MessageBuilder::new()
        .message_id(message_id(m.id, seed))
        .date(m.date)
        .subject(m.subject.clone())
        .body(body);
    if let (Some(from), Some(to)) = (person(m.from), person(m.to)) {
        message = message.from(from).to(to);
    }
    if let Some(parent) = m.references.last() {
        let refs: Vec<String> = m.references.iter().map(|r| message_id(*r, seed)).collect();
        message = message
            .in_reply_to(message_id(*parent, seed))
            .references(refs);
    }
    message.write_to_vec()
}
// ANCHOR_END: build_message
