//! Renders `* n FETCH (…)` lines (`_FETCH_*` in `Imapd.sys.mjs`).
use imap_codec::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName, Section};
use jiff::Timestamp;

use super::sections::{header, header_fields, partial, text};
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
        MessageDataItemName::Rfc822 => return Some(literal("RFC822", raw)),
        MessageDataItemName::Rfc822Header => return Some(literal("RFC822.HEADER", header(raw))),
        MessageDataItemName::Rfc822Text => return Some(literal("RFC822.TEXT", text(raw))),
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
        // ENVELOPE, BODYSTRUCTURE and BODY come in 8.1a.2d, BINARY in 8.7.1.
        _ => return None,
    };
    Some(line.into_bytes())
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
        // RFC 3501 §6.4.5: part 1 of a single-part message is its body.
        Some(Section::Part(part))
            if part.0.as_ref().len() == 1 && part.0.as_ref()[0].get() == 1 =>
        {
            ("1".to_owned(), text(raw).to_vec())
        }
        Some(_) => return None,
    })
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
