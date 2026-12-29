//! One MIME part, transfer-decoded: `BINARY.PEEK[<part>]` when the server
//! has BINARY (RFC 3516), else the part's MIME headers and its encoded
//! body, decoded here.
use imap_next::imap_types::core::NString8;
use imap_next::imap_types::fetch::{MessageDataItem, Section};
use imap_next::imap_types::response::Data;
use mail_parser::MessageParser;
use mrv_mime::{PartId, decoded_part};
use mrv_types::DecodedPart;

use crate::{CapabilityFlags, ImapConnection, ImapError};

// ANCHOR: fetch_part
/// The decoded bytes of `part` (an IMAP section such as `2.1`) of message
/// `uid`.
///
/// # Errors
///
/// [`ImapError::Protocol`] when the server has no such message or part;
/// [`ImapError::No`], [`ImapError::Bad`] and connection errors as they
/// happen.
pub async fn fetch_part(
    conn: &mut ImapConnection,
    uid: u32,
    part: &str,
) -> Result<DecodedPart, ImapError> {
    let bytes = if conn.capabilities().has(CapabilityFlags::BINARY) {
        fetch_binary(conn, uid, part).await?
    } else {
        fetch_and_decode(conn, uid, part).await?
    };
    Ok(DecodedPart {
        part_id: part.to_owned(),
        bytes,
    })
}
// ANCHOR_END: fetch_part

async fn fetch_binary(
    conn: &mut ImapConnection,
    uid: u32,
    part: &str,
) -> Result<Vec<u8>, ImapError> {
    let command = format!("UID FETCH {uid} (BINARY.PEEK[{part}])");
    let completed = conn.execute_raw(&command).await?.into_ok()?;
    let found = items_of(&completed.data, uid).and_then(|items| {
        items.iter().find_map(|item| match item {
            MessageDataItem::Binary { value, .. } => Some(binary_bytes(value)),
            _ => None,
        })
    });
    found.ok_or_else(|| ImapError::protocol(format!("no part {part} in UID {uid}")))
}

fn binary_bytes(value: &NString8<'_>) -> Vec<u8> {
    match value {
        NString8::NString(text) => text.0.as_ref().map_or_default(|d| d.as_ref().to_vec()),
        NString8::Literal8(literal) => literal.data.to_vec(),
    }
}

/// `BODY.PEEK[<part>.MIME]` and `BODY.PEEK[<part>]`, joined into a small
/// message whose one part the MIME parser decodes.
async fn fetch_and_decode(
    conn: &mut ImapConnection,
    uid: u32,
    part: &str,
) -> Result<Vec<u8>, ImapError> {
    let command = format!("UID FETCH {uid} (BODY.PEEK[{part}.MIME] BODY.PEEK[{part}])");
    let completed = conn.execute_raw(&command).await?.into_ok()?;
    let items = items_of(&completed.data, uid)
        .ok_or_else(|| ImapError::protocol(format!("no message with UID {uid}")))?;
    let (mut mime, mut body) = (None, None);
    for item in items {
        let MessageDataItem::BodyExt { section, data, .. } = item else {
            continue;
        };
        let bytes = data.0.as_ref().map_or_default(|d| d.as_ref().to_vec());
        match section {
            Some(Section::Mime(_)) => mime = Some(bytes),
            Some(Section::Part(_)) => body = Some(bytes),
            _ => {}
        }
    }
    let (Some(mime), Some(body)) = (mime, body) else {
        return Err(ImapError::protocol(format!("no part {part} in UID {uid}")));
    };
    let mut raw = mime;
    if !raw.ends_with(b"\r\n\r\n") {
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(&body);
    let decoded = MessageParser::new()
        .parse(&raw)
        .and_then(|message| decoded_part(&message, &PartId::root()));
    decoded.ok_or_else(|| ImapError::protocol(format!("part {part} of UID {uid} won't decode")))
}

/// The items of the `FETCH` for `uid`, if the server reported it.
fn items_of<'a>(data: &'a [Data<'_>], uid: u32) -> Option<&'a [MessageDataItem<'a>]> {
    data.iter().find_map(|data| match data {
        Data::Fetch { items, .. }
            if items
                .as_ref()
                .iter()
                .any(|item| matches!(item, MessageDataItem::Uid(found) if found.get() == uid)) =>
        {
            Some(items.as_ref())
        }
        _ => None,
    })
}
