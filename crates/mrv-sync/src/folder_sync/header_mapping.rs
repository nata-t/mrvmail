//! From what the server said about a message to the row ingest writes.
//! `ENVELOPE` and the fetched header fields are joined back into one header
//! block, so the Phase 4 parser (RFC 2047 decoding, `References`, priority)
//! does the same work for a synced message as for an imported one.
use mrv_mailbox::{HeaderOnlyMessage, PrepareContext, PreparedMessage};
use mrv_mime::{CidRefs, PartId, PartNode, attachment_list, parse_headers};
use mrv_types::{BodyPart, Envelope, EnvelopeAddress, FetchedHeader};

// ANCHOR: to_prepared
/// The ingest input for one fetched header. The date is the `Date` header
/// from `ENVELOPE`, else `INTERNALDATE` (Thunderbird falls back to
/// `Received`, which costs a header fetch; the server's arrival time says
/// the same). `has_attachments` follows the Phase 5 rules over
/// `BODYSTRUCTURE`, so a list row is right before the body is downloaded.
#[must_use]
pub fn to_prepared(header: FetchedHeader, ctx: &PrepareContext) -> PreparedMessage {
    let has_attachments = header.body_structure.as_ref().is_some_and(has_attachments);
    let message = HeaderOnlyMessage {
        headers: parse_headers(&header_block(&header)),
        flags: header.flags,
        keywords: header.keywords,
        size: u64::from(header.size.unwrap_or(0)),
        fallback_date: header.internal_date,
    };
    let mut prepared = PreparedMessage::from_headers(message, ctx);
    prepared.has_attachments = has_attachments;
    prepared
}
// ANCHOR_END: to_prepared

/// The fetched fields as sent, plus a line for each `ENVELOPE` field the
/// fetch didn't already cover (`Reply-To` and `In-Reply-To` are in both).
fn header_block(header: &FetchedHeader) -> Vec<u8> {
    let mut block = Vec::new();
    if let Some(envelope) = &header.envelope {
        let present = String::from_utf8_lossy(&header.header_fields).to_ascii_lowercase();
        for (name, value) in envelope_lines(envelope) {
            if !present.contains(&format!("\n{}:", name.to_ascii_lowercase()))
                && !present.starts_with(&format!("{}:", name.to_ascii_lowercase()))
            {
                block.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
            }
        }
    }
    block.extend_from_slice(&header.header_fields);
    if !block.ends_with(b"\r\n\r\n") {
        block.extend_from_slice(b"\r\n");
    }
    block
}

fn envelope_lines(envelope: &Envelope) -> Vec<(&'static str, String)> {
    let mut lines = Vec::new();
    let mut text = |name, value: &Option<String>| {
        if let Some(value) = value {
            lines.push((name, value.clone()));
        }
    };
    text("Date", &envelope.date);
    text("Subject", &envelope.subject);
    text("In-Reply-To", &envelope.in_reply_to);
    text("Message-ID", &envelope.message_id);
    let mut list = |name, addresses: &[EnvelopeAddress]| {
        if !addresses.is_empty() {
            lines.push((name, address_list(addresses)));
        }
    };
    list("From", &envelope.from);
    list("Sender", &envelope.sender);
    list("Reply-To", &envelope.reply_to);
    list("To", &envelope.to);
    list("Cc", &envelope.cc);
    list("Bcc", &envelope.bcc);
    lines
}

/// `Name <mailbox@host>, …`; a group's start and end markers (RFC 9051
/// §7.5.2: no host) print as `Name:` and `;`.
fn address_list(addresses: &[EnvelopeAddress]) -> String {
    let mut out = String::new();
    for address in addresses {
        let piece = match (&address.email(), &address.mailbox, &address.name) {
            (Some(email), _, Some(name)) => format!("{name} <{email}>"),
            (Some(email), _, None) => email.clone(),
            (None, Some(group), _) => format!("{group}:"),
            (None, None, _) => ";".to_owned(),
        };
        if !out.is_empty() && !piece.starts_with(';') && !out.ends_with(':') {
            out.push_str(", ");
        }
        out.push_str(&piece);
    }
    out
}

/// Whether the message has a listed attachment, by the rules of
/// `mrv_mime::attachment_list` over a tree built from `BODYSTRUCTURE`.
fn has_attachments(structure: &BodyPart) -> bool {
    let tree = part_node(structure, PartId::root());
    attachment_list(&tree, &CidRefs::default())
        .iter()
        .any(|attachment| !attachment.is_inline)
}

/// A `BODYSTRUCTURE` node as the Phase 5 part tree sees it. An embedded
/// message's parts sit under one `$` body node, as `build_part_tree` does.
pub(crate) fn part_node(part: &BodyPart, id: PartId) -> PartNode {
    let children = if part.mime_type == "message/rfc822" && !part.children.is_empty() {
        vec![message_body(part, id.rfc822_body())]
    } else {
        numbered_children(&part.children, &id)
    };
    PartNode {
        id,
        content_type: part.mime_type.clone(),
        charset: part.charset.clone(),
        flowed: None,
        disposition: part.disposition.clone(),
        filename: part.filename.clone(),
        content_id: part.content_id.clone(),
        start: None,
        subject: None,
        decoded_size: u64::from(part.size.unwrap_or(0)),
        children,
    }
}

fn numbered_children(children: &[BodyPart], parent: &PartId) -> Vec<PartNode> {
    children
        .iter()
        .zip(1..)
        .map(|(child, n)| part_node(child, parent.child(n)))
        .collect()
}

/// The body of an embedded message: its one part, or a `multipart/mixed`
/// standing in for the multipart whose children we were given.
fn message_body(message: &BodyPart, id: PartId) -> PartNode {
    if let [only] = message.children.as_slice() {
        return part_node(only, id);
    }
    let children = numbered_children(&message.children, &id);
    PartNode {
        id,
        content_type: "multipart/mixed".to_owned(),
        charset: None,
        flowed: None,
        disposition: None,
        filename: None,
        content_id: None,
        start: None,
        subject: None,
        decoded_size: 0,
        children,
    }
}

#[cfg(test)]
#[path = "header_mapping_tests.rs"]
mod tests;
