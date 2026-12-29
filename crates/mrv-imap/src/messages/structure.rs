//! `ENVELOPE` and `BODYSTRUCTURE` as the wire types give them, into the
//! protocol-neutral `Envelope` and `BodyPart` (RFC 9051 §7.5.2).
use imap_next::imap_types::body::{BodyStructure, Disposition, SpecificFields};
use imap_next::imap_types::core::{IString, NString};
use imap_next::imap_types::envelope::{Address, Envelope as WireEnvelope};
use mrv_types::{BodyPart, Envelope, EnvelopeAddress};

pub(crate) fn envelope(wire: &WireEnvelope<'_>) -> Envelope {
    Envelope {
        date: text(&wire.date),
        subject: text(&wire.subject),
        from: addresses(&wire.from),
        sender: addresses(&wire.sender),
        reply_to: addresses(&wire.reply_to),
        to: addresses(&wire.to),
        cc: addresses(&wire.cc),
        bcc: addresses(&wire.bcc),
        in_reply_to: text(&wire.in_reply_to),
        message_id: text(&wire.message_id),
    }
}

fn addresses(list: &[Address<'_>]) -> Vec<EnvelopeAddress> {
    list.iter()
        .map(|address| EnvelopeAddress {
            name: text(&address.name),
            mailbox: text(&address.mailbox),
            host: text(&address.host),
        })
        .collect()
}

// ANCHOR: body_part
/// The MIME tree with IMAP part numbers: a non-multipart message is part
/// `1`; a multipart's children are `1`, `2`, …; a `message/rfc822` part
/// `n` holds its own message's parts as `n.1`, `n.2`, … (RFC 9051 §6.4.5).
pub(crate) fn body_part(structure: &BodyStructure<'_>, id: &str) -> BodyPart {
    match structure {
        BodyStructure::Single {
            body,
            extension_data,
        } => {
            let id = if id.is_empty() { "1" } else { id };
            let disposition = extension_data.as_ref().and_then(|data| data.tail.as_ref());
            let mut part = single_part(body, id, disposition);
            if let SpecificFields::Message { body_structure, .. } = &body.specific {
                part.children = message_children(body_structure, id);
            }
            part
        }
        BodyStructure::Multi {
            bodies,
            subtype,
            extension_data,
        } => {
            let prefix = if id.is_empty() {
                String::new()
            } else {
                format!("{id}.")
            };
            let children = bodies
                .as_ref()
                .iter()
                .zip(1..)
                .map(|(child, n)| body_part(child, &format!("{prefix}{n}")))
                .collect();
            let disposition = extension_data.as_ref().and_then(|data| data.tail.as_ref());
            BodyPart {
                part_id: id.to_owned(),
                mime_type: format!("multipart/{}", lower(subtype)),
                disposition: disposition_type(disposition),
                children,
                ..BodyPart::default()
            }
        }
    }
}
// ANCHOR_END: body_part

/// The parts inside an embedded message: a multipart body lends its
/// children, a single body is `<id>.1`.
fn message_children(inner: &BodyStructure<'_>, id: &str) -> Vec<BodyPart> {
    match inner {
        BodyStructure::Multi { .. } => body_part(inner, id).children,
        BodyStructure::Single { .. } => vec![body_part(inner, &format!("{id}.1"))],
    }
}

fn single_part(
    body: &imap_next::imap_types::body::Body<'_>,
    id: &str,
    disposition: Option<&Disposition<'_>>,
) -> BodyPart {
    let mime_type = match &body.specific {
        SpecificFields::Basic { r#type, subtype } => {
            format!("{}/{}", lower(r#type), lower(subtype))
        }
        SpecificFields::Message { .. } => "message/rfc822".to_owned(),
        SpecificFields::Text { subtype, .. } => format!("text/{}", lower(subtype)),
    };
    let params = &body.basic.parameter_list;
    BodyPart {
        part_id: id.to_owned(),
        mime_type,
        charset: param(params, "charset"),
        encoding: Some(lower(&body.basic.content_transfer_encoding)),
        filename: disposition_param(disposition, "filename").or_else(|| param(params, "name")),
        disposition: disposition_type(disposition),
        content_id: text(&body.basic.id).map(|id| id.trim_matches(['<', '>']).to_owned()),
        size: Some(body.basic.size),
        children: Vec::new(),
    }
}

fn disposition_type(disposition: Option<&Disposition<'_>>) -> Option<String> {
    let (kind, _) = disposition?.disposition.as_ref()?;
    Some(lower(kind))
}

fn disposition_param(disposition: Option<&Disposition<'_>>, name: &str) -> Option<String> {
    let (_, params) = disposition?.disposition.as_ref()?;
    param(params, name)
}

fn param(params: &[(IString<'_>, IString<'_>)], name: &str) -> Option<String> {
    params
        .iter()
        .find(|(key, _)| lower(key) == name)
        .map(|(_, value)| String::from_utf8_lossy(value.as_ref()).into_owned())
}

fn lower(value: &IString<'_>) -> String {
    String::from_utf8_lossy(value.as_ref()).to_ascii_lowercase()
}

fn text(value: &NString<'_>) -> Option<String> {
    value
        .0
        .as_ref()
        .map(|inner| String::from_utf8_lossy(inner.as_ref()).into_owned())
}
