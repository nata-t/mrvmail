//! A message as the first sync pass sees it: flags, dates, size, the
//! `ENVELOPE` and the header fields that `ENVELOPE` doesn't cover
//! (Thunderbird's `IMAP_DB_HEADERS`), plus the `BODYSTRUCTURE`.
use super::BodyPart;
use crate::MessageFlags;

// ANCHOR: fetched_header
/// Everything one `UID FETCH` item tells about a message before its body
/// is downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FetchedHeader {
    pub uid: u32,
    pub modseq: Option<u64>,
    pub flags: MessageFlags,
    pub keywords: Vec<String>,
    /// `INTERNALDATE` as Unix seconds: the fallback when `Date` is missing.
    pub internal_date: Option<i64>,
    /// `RFC822.SIZE`, which some servers get wrong (`test_imapChunks.js`).
    pub size: Option<u32>,
    pub envelope: Option<Envelope>,
    /// The raw `BODY[HEADER.FIELDS (…)]` literal, CRLF lines, as sent.
    pub header_fields: Vec<u8>,
    pub body_structure: Option<BodyPart>,
}
// ANCHOR_END: fetched_header

/// `ENVELOPE` (RFC 9051 §7.5.2): strings are as the server sent them,
/// encoded words included, so they decode with the rest of the headers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Envelope {
    pub date: Option<String>,
    pub subject: Option<String>,
    pub from: Vec<EnvelopeAddress>,
    pub sender: Vec<EnvelopeAddress>,
    pub reply_to: Vec<EnvelopeAddress>,
    pub to: Vec<EnvelopeAddress>,
    pub cc: Vec<EnvelopeAddress>,
    pub bcc: Vec<EnvelopeAddress>,
    pub in_reply_to: Option<String>,
    pub message_id: Option<String>,
}

/// One `ENVELOPE` address: `(name adl mailbox host)` without the obsolete
/// route. A group's start and end markers have no host.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnvelopeAddress {
    pub name: Option<String>,
    pub mailbox: Option<String>,
    pub host: Option<String>,
}

impl EnvelopeAddress {
    /// `mailbox@host`, or `None` for a group marker.
    #[must_use]
    pub fn email(&self) -> Option<String> {
        let mailbox = self.mailbox.as_deref()?;
        let host = self.host.as_deref()?;
        Some(format!("{mailbox}@{host}"))
    }
}
