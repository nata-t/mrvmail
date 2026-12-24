//! ENVELOPE, BODY and BODYSTRUCTURE from the raw message (RFC 3501 §7.4.2;
//! `_FETCH_BODYSTRUCTURE` in `Imapd.sys.mjs`).
use mail_parser::{AddressList, ContentType, MessagePart, MessageRef, PartKind};

use super::imap_string::{list, list_or_nil, nstring, string};
use super::sections::header_fields;

/// `(date subject from sender reply-to to cc bcc in-reply-to message-id)`.
/// Sender and Reply-To default to From, as the RFC asks.
pub(crate) fn envelope(message: &MessageRef<'_>) -> Vec<u8> {
    let raw_headers = message.root_part().raw_headers();
    let field = |name: &str| raw_field(raw_headers, name);
    let from = addresses(message.from());
    let or_from = |list: Vec<u8>| if list == b"NIL" { from.clone() } else { list };
    list(&[
        nstring(field("Date").as_deref()),
        nstring(field("Subject").as_deref()),
        from.clone(),
        or_from(addresses(message.sender())),
        or_from(addresses(message.reply_to())),
        addresses(message.to()),
        addresses(message.cc()),
        addresses(message.bcc()),
        nstring(field("In-Reply-To").as_deref()),
        nstring(field("Message-ID").as_deref()),
    ])
}

/// A header field's value as written, unfolded and trimmed.
fn raw_field(raw_headers: &[u8], name: &str) -> Option<String> {
    let field = header_fields(raw_headers, &[name.to_owned()], true);
    let text = String::from_utf8_lossy(&field);
    let (_, value) = text.split_once(':')?;
    Some(value.replace("\r\n", "").trim().to_owned())
}

/// `((name NIL mailbox host) …)`; groups are flattened to their members.
fn addresses(found: Option<AddressList<'_>>) -> Vec<u8> {
    let Some(found) = found else {
        return b"NIL".to_vec();
    };
    let items: Vec<Vec<u8>> = found
        .mailboxes()
        .map(|mailbox| {
            let address = mailbox.address().unwrap_or_default();
            let (local, host) = address.split_once('@').unwrap_or((address, ""));
            let host = (!host.is_empty()).then_some(host);
            list(&[
                nstring(mailbox.name()),
                b"NIL".to_vec(),
                nstring(Some(local)),
                nstring(host),
            ])
        })
        .collect();
    list_or_nil(&items)
}

/// BODY (`extended = false`) or BODYSTRUCTURE of a part.
pub(crate) fn body_structure(part: &MessagePart<'_>, extended: bool) -> Vec<u8> {
    if part.is_multipart() {
        multipart_structure(part, extended)
    } else {
        single_structure(part, extended)
    }
}

/// `(part)(part) "MIXED"`, plus `("BOUNDARY" …) NIL NIL NIL` when extended.
fn multipart_structure(part: &MessagePart<'_>, extended: bool) -> Vec<u8> {
    let sub = part
        .content_type()
        .and_then(|c| c.subtype())
        .unwrap_or("mixed");
    let mut out = vec![b'('];
    out.extend(
        part.children()
            .flat_map(|child| body_structure(&child, extended)),
    );
    out.push(b' ');
    out.extend(string(sub.to_ascii_uppercase().as_bytes()));
    if extended {
        out.push(b' ');
        out.extend(params(part));
        out.extend(b" NIL NIL NIL");
    }
    out.push(b')');
    out
}

/// type, subtype, params, id, description, encoding, size; then the
/// envelope and structure of a `message/rfc822`, the line count of text.
fn single_structure(part: &MessagePart<'_>, extended: bool) -> Vec<u8> {
    let content_type = part.content_type();
    let main = content_type.as_ref().map_or("text", |c| c.ctype());
    let sub = content_type
        .as_ref()
        .and_then(ContentType::subtype)
        .unwrap_or("plain");
    let body = part.raw_body();
    let encoding = part.content_transfer_encoding().unwrap_or("7BIT");
    let mut fields = vec![
        string(main.to_ascii_uppercase().as_bytes()),
        string(sub.to_ascii_uppercase().as_bytes()),
        params(part),
        nstring(part.content_id()),
        nstring(part.content_description()),
        string(encoding.to_ascii_uppercase().as_bytes()),
        body.len().to_string().into_bytes(),
    ];
    if let PartKind::Message(nested) = part.kind() {
        fields.push(envelope(&nested));
        fields.push(body_structure(&nested.root_part(), extended));
    }
    if main.eq_ignore_ascii_case("text") || part.is_message() {
        fields.push(line_count(body).to_string().into_bytes());
    }
    if extended {
        fields.extend([
            b"NIL".to_vec(),
            disposition(part),
            b"NIL".to_vec(),
            b"NIL".to_vec(),
        ]);
    }
    list(&fields)
}

/// `("CHARSET" "UTF-8" …)` or `NIL`. A text part with no type gets the
/// RFC 2045 default `us-ascii`.
fn params(part: &MessagePart<'_>) -> Vec<u8> {
    let Some(content_type) = part.content_type() else {
        return b"(\"CHARSET\" \"us-ascii\")".to_vec();
    };
    let items: Vec<Vec<u8>> = content_type
        .attributes()
        .flat_map(|(name, value)| {
            [
                string(name.to_ascii_uppercase().as_bytes()),
                string(value.as_bytes()),
            ]
        })
        .collect();
    list_or_nil(&items)
}

fn disposition(part: &MessagePart<'_>) -> Vec<u8> {
    let Some(disposition) = part.content_disposition() else {
        return b"NIL".to_vec();
    };
    let kind = string(disposition.ctype().to_ascii_uppercase().as_bytes());
    let items: Vec<Vec<u8>> = disposition
        .attributes()
        .flat_map(|(name, value)| {
            [
                string(name.to_ascii_uppercase().as_bytes()),
                string(value.as_bytes()),
            ]
        })
        .collect();
    list(&[kind, list_or_nil(&items)])
}

fn line_count(body: &[u8]) -> usize {
    body.windows(2).filter(|w| w == b"\r\n").count()
}
