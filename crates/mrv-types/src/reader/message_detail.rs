use serde::Serialize;

use crate::MessageId;

/// One mailbox of an address header: `Ana Lee <ana@example.com>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct EmailAddress {
    pub name: Option<String>,
    pub address: String,
}

/// The header fields the reader shows: Thunderbird's `gExpandedHeaderList`
/// (`TB/mail/base/content/msgHdrView.js`). The last group is filled only
/// with `reading.show_all_headers`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct HeaderView {
    pub subject: Option<String>,
    pub from: Vec<EmailAddress>,
    /// Dropped when it equals From or To.
    pub reply_to: Vec<EmailAddress>,
    pub to: Vec<EmailAddress>,
    pub cc: Vec<EmailAddress>,
    pub bcc: Vec<EmailAddress>,
    pub newsgroups: Vec<String>,
    pub followup_to: Vec<String>,
    /// Message-IDs, oldest first.
    pub references: Vec<String>,
    pub content_base: Option<String>,
    /// Tag labels, from the message's tags.
    pub tags: Vec<String>,
    pub list_id: Option<String>,
    /// Unix milliseconds, as in `MessageRow`.
    pub date: i64,
    /// Whether the fields below were filled (`reading.show_all_headers`).
    pub all_headers: bool,
    /// Dropped when its mailbox is one of From's.
    pub sender: Vec<EmailAddress>,
    pub in_reply_to: Vec<String>,
    pub message_id: Option<String>,
    pub user_agent: Option<String>,
    pub organization: Option<String>,
}

/// What kind of body the reader shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    Html,
    Plain,
    /// The message has no displayable body (only attachments, or nothing).
    None,
}

/// The body part chosen for display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct BodyInfo {
    pub kind: BodyKind,
    /// The jsmime part number of the body; `None` when `kind` is `none`.
    pub part_id: Option<String>,
}

/// One attachment row, for the attachment list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct AttachmentView {
    pub id: i64,
    pub part_id: String,
    pub file_name: String,
    pub content_type: String,
    pub size: Option<u64>,
    pub content_id: Option<String>,
    /// Shown inside the body through `cid:`; the list hides it.
    pub is_inline: bool,
}

/// One line of the part outline: a part and how deep it sits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct PartOutline {
    pub part_id: String,
    pub depth: u32,
    pub content_type: String,
    pub size: u64,
    pub file_name: Option<String>,
}

/// Remote content in one message, for the banner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct RemoteSummary {
    /// Remote content is there and isn't allowed: show the banner.
    pub blocked: bool,
    /// Remote references in the body (an image used twice counts twice).
    pub count: u32,
    /// Their hosts, lowercase.
    pub hosts: Vec<String>,
    /// The sender's normalized address, for "Always for …".
    pub sender: Option<String>,
    /// The sender's domain, unless it is a public suffix, for "Always for @…".
    pub domain: Option<String>,
}

/// Everything the reader needs about one message apart from its rendered
/// body, which loads separately through `mrv://`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct MessageDetail {
    pub id: MessageId,
    pub header: HeaderView,
    pub body: BodyInfo,
    pub attachments: Vec<AttachmentView>,
    pub part_outline: Vec<PartOutline>,
    pub remote: RemoteSummary,
    pub info: MessageInfo,
}

/// How much of a message's body is stored (`messages.body_state`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum BodyAvailability {
    /// Only the headers so far; opening it fetches the body (9.7).
    Headers,
    /// The first part of a large message; attachments fetch on demand.
    Partial,
    #[default]
    Full,
}

/// Facts about the stored message, for the reader's Details panel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct MessageInfo {
    /// The folders it is filed in (several for a Gmail message with labels).
    pub folders: Vec<String>,
    /// Whether the body is here, in part, or still on the server.
    pub body: BodyAvailability,
    /// Its size in bytes, as stored.
    pub size: u64,
    /// The `Message-ID` header, without angle brackets.
    pub message_id: Option<String>,
}
