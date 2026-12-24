//! Renders `* n FETCH (…)` lines (`_FETCH_*` in `Imapd.sys.mjs`).
use imap_codec::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName, Section};
use jiff::Timestamp;
use mail_parser::{Message, MessageParser};

use super::part_sections::part_section;
use super::sections::{header, header_fields, partial, text};
use super::structure::{body_structure, envelope};
use crate::fake_imap::extensions::binary;
use crate::fake_imap::model::FakeMessage;

/// The items a FETCH asks for, with macros expanded.
pub(crate) fn item_names<'a>(
    names: &'a MacroOrMessageDataItemNames<'static>,
) -> Vec<MessageDataItemName<'a>> {
    match names {
        MacroOrMessageDataItemNames::Macro(macro_name) => macro_name.expand(),
        MacroOrMessageDataItemNames::MessageDataItemNames(names) => names.clone(),
    }
}

/// `true` for a `BODY[…]` (not `BODY.PEEK[…]`) or `RFC822`/`RFC822.TEXT`,
/// which set `\Seen` (RFC 3501 §6.4.5).
pub(crate) fn sets_seen(names: &[MessageDataItemName<'_>]) -> bool {
    names.iter().any(|name| {
        matches!(
            name,
            MessageDataItemName::BodyExt { peek: false, .. }
                | MessageDataItemName::Rfc822
                | MessageDataItemName::Rfc822Text
        )
    })
}

/// One FETCH line. A UID command always reports the UID (RFC 3501 §6.4.8).
pub(crate) fn fetch_line(
    seq: u32,
    message: &FakeMessage,
    names: &[MessageDataItemName<'_>],
    uid: bool,
) -> Vec<u8> {
    let mut parts = Vec::new();
    if uid && !names.contains(&MessageDataItemName::Uid) {
        parts.push(format!("UID {}", message.uid).into_bytes());
    }
    parts.extend(names.iter().filter_map(|name| render(name, message)));
    let mut line = format!("* {seq} FETCH (").into_bytes();
    line.extend(parts.join(&b' '));
    line.push(b')');
    line
}

fn render(name: &MessageDataItemName<'_>, message: &FakeMessage) -> Option<Vec<u8>> {
    let raw = &message.raw;
    let line = match name {
        MessageDataItemName::Uid => format!("UID {}", message.uid),
        MessageDataItemName::Flags => format!("FLAGS ({})", message.flags.join(" ")),
        MessageDataItemName::InternalDate => {
            format!("INTERNALDATE \"{}\"", imap_date(message.internal_date))
        }
        MessageDataItemName::Rfc822Size => format!("RFC822.SIZE {}", message.size()),
        MessageDataItemName::ModSeq => format!("MODSEQ ({})", message.modseq),
        MessageDataItemName::Rfc822
        | MessageDataItemName::Rfc822Header
        | MessageDataItemName::Rfc822Text => return rfc822_item(name, raw),
        MessageDataItemName::BodyExt {
            section,
            partial: range,
            ..
        } => {
            let (spec, data) = section_data(section.as_ref(), raw)?;
            let origin = range.map_or_else(String::new, |(start, _)| format!("<{start}>"));
            return Some(literal(
                &format!("BODY[{spec}]{origin}"),
                partial(&data, *range),
            ));
        }
        MessageDataItemName::Envelope
        | MessageDataItemName::BodyStructure
        | MessageDataItemName::Body => return structure_items(name, raw),
        MessageDataItemName::Binary {
            section, partial, ..
        } => return binary::render(raw, section, *partial),
        MessageDataItemName::BinarySize { section } => return binary::render_size(raw, section),
    };
    Some(line.into_bytes())
}

/// The RFC822 shorthands (RFC 3501 §6.4.5): the whole message, its header
/// or its text, as literals.
fn rfc822_item(name: &MessageDataItemName<'_>, raw: &[u8]) -> Option<Vec<u8>> {
    match name {
        MessageDataItemName::Rfc822 => Some(literal("RFC822", raw)),
        MessageDataItemName::Rfc822Header => Some(literal("RFC822.HEADER", header(raw))),
        MessageDataItemName::Rfc822Text => Some(literal("RFC822.TEXT", text(raw))),
        _ => None,
    }
}

/// The section spec as the response repeats it, and its bytes. `None` for
/// the parts of a multipart message, which need its structure.
fn section_data(section: Option<&Section<'_>>, raw: &[u8]) -> Option<(String, Vec<u8>)> {
    let names = |list: &[imap_codec::imap_types::core::AString<'_>]| -> Vec<String> {
        list.iter()
            .map(|n| String::from_utf8_lossy(n.as_ref()).into_owned())
            .collect()
    };
    Some(match section {
        None => (String::new(), raw.to_vec()),
        Some(Section::Header(None)) => ("HEADER".to_owned(), header(raw).to_vec()),
        Some(Section::Text(None)) => ("TEXT".to_owned(), text(raw).to_vec()),
        Some(Section::HeaderFields(None, list)) => {
            let list = names(list.as_ref());
            (
                format!("HEADER.FIELDS ({})", list.join(" ")),
                header_fields(raw, &list, true),
            )
        }
        Some(Section::HeaderFieldsNot(None, list)) => {
            let list = names(list.as_ref());
            (
                format!("HEADER.FIELDS.NOT ({})", list.join(" ")),
                header_fields(raw, &list, false),
            )
        }
        Some(section) => {
            let list = match section {
                Section::HeaderFields(_, list) | Section::HeaderFieldsNot(_, list) => {
                    names(list.as_ref())
                }
                _ => Vec::new(),
            };
            return part_section(raw, section, &list);
        }
    })
}

/// ENVELOPE, BODYSTRUCTURE and BODY, from the parsed message.
fn structure_items(name: &MessageDataItemName<'_>, raw: &[u8]) -> Option<Vec<u8>> {
    match name {
        MessageDataItemName::Envelope => structure_item(raw, "ENVELOPE", |m| envelope(&m.root())),
        MessageDataItemName::BodyStructure => structure_item(raw, "BODYSTRUCTURE", |m| {
            body_structure(&m.root().root_part(), true)
        }),
        MessageDataItemName::Body => structure_item(raw, "BODY", |m| {
            body_structure(&m.root().root_part(), false)
        }),
        _ => None,
    }
}

/// `LABEL <structure>`, from the parsed message; `None` if it won't parse.
fn structure_item(
    raw: &[u8],
    label: &str,
    render: impl Fn(&Message<'_>) -> Vec<u8>,
) -> Option<Vec<u8>> {
    let message = MessageParser::new().parse(raw)?;
    let mut out = format!("{label} ").into_bytes();
    out.extend(render(&message));
    Some(out)
}

fn literal(label: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("{label} {{{}}}\r\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out
}

/// RFC 3501 `date-time`, in UTC: `17-Jul-1996 09:44:25 +0000`.
pub(crate) fn imap_date(date: Timestamp) -> String {
    date.strftime("%d-%b-%Y %H:%M:%S +0000").to_string()
}
