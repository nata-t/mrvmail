//! One `* n FETCH (…)` into a [`FetchedHeader`].
use imap_next::imap_types::fetch::{MessageDataItem, Section};
use mrv_types::FetchedHeader;

use super::flags::flags_from_imap;
use super::structure::{body_part, envelope};

/// The header the items describe, or `None` without a `UID` item, which a
/// `UID FETCH` reply always has (RFC 9051 §6.4.9).
pub(crate) fn fetched_header(items: &[MessageDataItem<'_>]) -> Option<FetchedHeader> {
    let mut header = FetchedHeader::default();
    for item in items {
        apply(&mut header, item);
    }
    (header.uid != 0).then_some(header)
}

fn apply(header: &mut FetchedHeader, item: &MessageDataItem<'_>) {
    match item {
        MessageDataItem::Uid(uid) => header.uid = uid.get(),
        MessageDataItem::ModSeq(modseq) => header.modseq = Some(modseq.get()),
        MessageDataItem::Flags(flags) => {
            let (bits, keywords) = flags_from_imap(flags);
            header.flags = bits;
            header.keywords = keywords;
        }
        MessageDataItem::InternalDate(date) => {
            header.internal_date = Some(date.as_ref().timestamp());
        }
        MessageDataItem::Rfc822Size(size) => header.size = Some(*size),
        MessageDataItem::Envelope(wire) => header.envelope = Some(envelope(wire)),
        MessageDataItem::BodyStructure(structure) | MessageDataItem::Body(structure) => {
            header.body_structure = Some(body_part(structure, ""));
        }
        MessageDataItem::BodyExt {
            section: Some(Section::HeaderFields(None, _) | Section::Header(None)),
            data,
            ..
        } => {
            header.header_fields = data.0.as_ref().map_or_default(|d| d.as_ref().to_vec());
        }
        _ => {}
    }
}
