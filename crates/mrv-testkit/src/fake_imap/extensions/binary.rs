//! BINARY (RFC 3516; `IMAP_RFC3516_extension`): `BINARY[section]` returns a
//! part with its transfer encoding undone, as a `literal8`, and
//! `BINARY.SIZE[section]` its decoded size.
use std::num::NonZeroU32;

use mail_parser::{MessageParser, MessagePart, MessageRef};

use super::announce_only;

announce_only!(
    /// Announces `BINARY`; the FETCH renderer handles the items.
    Binary,
    "BINARY"
);

/// `BINARY[1.2]<0> ~{n}` followed by the decoded bytes; `None` when the
/// message has no such part.
pub(crate) fn render(
    raw: &[u8],
    section: &[NonZeroU32],
    partial: Option<(u32, NonZeroU32)>,
) -> Option<Vec<u8>> {
    let message = MessageParser::new().parse(raw)?;
    let decoded = decoded_part(&message.root(), section)?;
    let (origin, data) = match partial {
        Some((start, length)) => {
            let start = usize::try_from(start).ok()?;
            let end = start.saturating_add(usize::try_from(length.get()).ok()?);
            let slice = decoded.get(start..end.min(decoded.len())).unwrap_or(&[]);
            (format!("<{start}>"), slice.to_vec())
        }
        None => (String::new(), decoded),
    };
    let mut out = format!("BINARY[{}]{origin} ~{{{}}}\r\n", path(section), data.len()).into_bytes();
    out.extend(data);
    Some(out)
}

/// `BINARY.SIZE[1] n`: the decoded size (§4.2).
pub(crate) fn render_size(raw: &[u8], section: &[NonZeroU32]) -> Option<Vec<u8>> {
    let message = MessageParser::new().parse(raw)?;
    let decoded = decoded_part(&message.root(), section)?;
    Some(format!("BINARY.SIZE[{}] {}", path(section), decoded.len()).into_bytes())
}

fn path(section: &[NonZeroU32]) -> String {
    section
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

/// The part at `section`, with its Content-Transfer-Encoding undone
/// (`mail-parser` decodes base64 and quoted-printable as it parses). An
/// empty section is the whole message body.
fn decoded_part(root: &MessageRef<'_>, section: &[NonZeroU32]) -> Option<Vec<u8>> {
    let mut current: MessagePart<'_> = root.root_part();
    for (depth, number) in section.iter().enumerate() {
        if depth > 0
            && let Some(nested) = current.nested()
        {
            current = nested.root_part();
        }
        let index = usize::try_from(number.get() - 1).ok()?;
        if current.is_multipart() {
            current = current.children().nth(index)?;
        } else if index != 0 {
            return None;
        }
    }
    Some(current.decoded().into_owned())
}
