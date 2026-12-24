//! `BODY[1.2]`, `BODY[2.MIME]`, `BODY[3.HEADER]`…: sections inside a MIME
//! message, numbered as RFC 3501 §6.4.5 says.
use mail_parser::{MessageParser, MessagePart, MessageRef};

use imap_codec::imap_types::fetch::{Part, Section};

use super::sections::header_fields;

/// The section spec as the response repeats it, and its bytes; `None` when
/// the message has no such part.
pub(crate) fn part_section(
    raw: &[u8],
    section: &Section<'_>,
    names: &[String],
) -> Option<(String, Vec<u8>)> {
    let message = MessageParser::new().parse(raw)?;
    let root = message.root();
    let (path, suffix) = match section {
        Section::Part(path) => (path, ""),
        Section::Mime(path) => (path, ".MIME"),
        Section::Header(Some(path)) => (path, ".HEADER"),
        Section::Text(Some(path)) => (path, ".TEXT"),
        Section::HeaderFields(Some(path), _) => (path, ".HEADER.FIELDS"),
        Section::HeaderFieldsNot(Some(path), _) => (path, ".HEADER.FIELDS.NOT"),
        _ => return None,
    };
    let part = walk(&root, path)?;
    let data = match section {
        Section::Part(_) => part.raw_body().to_vec(),
        Section::Mime(_) => part.raw_headers().to_vec(),
        Section::Header(_) => part.nested()?.root_part().raw_headers().to_vec(),
        Section::Text(_) => part.nested()?.root_part().raw_body().to_vec(),
        Section::HeaderFields(..) | Section::HeaderFieldsNot(..) => {
            let keep = matches!(section, Section::HeaderFields(..));
            header_fields(part.nested()?.root_part().raw_headers(), names, keep)
        }
    };
    let numbers: Vec<String> = path.0.as_ref().iter().map(ToString::to_string).collect();
    let list = if names.is_empty() {
        String::new()
    } else {
        format!(" ({})", names.join(" "))
    };
    Some((format!("{}{suffix}{list}", numbers.join(".")), data))
}

/// The part a path names. Part 1 of a single-part message is the message
/// itself; a `message/rfc822` part's numbers continue inside its message.
fn walk<'m>(root: &MessageRef<'m>, path: &Part) -> Option<MessagePart<'m>> {
    let mut current = root.root_part();
    for (depth, &number) in path.0.as_ref().iter().enumerate() {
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
    Some(current)
}
