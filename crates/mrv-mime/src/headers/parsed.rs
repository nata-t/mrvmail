use super::Priority;

// ANCHOR: parsed_headers
/// The header fields the database stores, decoded to UTF-8. Address fields
/// keep the header's text (`"Doe, John" <j@x>`); splitting them into names
/// and addresses happens at ingest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedHeaders {
    /// The first ID of the last `Message-ID` header, without brackets.
    pub message_id: Option<String>,
    /// `References`, oldest first; else the first ID of `In-Reply-To`. A
    /// reference to the message's own ID is dropped.
    pub references: Vec<String>,
    /// Unix seconds from `Date`, if it could be read.
    pub date: Option<i64>,
    /// Unix seconds from the first `Received` header.
    pub received_date: Option<i64>,
    /// `From`, or `Sender` when there is no `From`.
    pub sender: Option<String>,
    /// Every `To`, joined with commas; else the Cc list; else the first newsgroup.
    pub recipients: Option<String>,
    pub cc_list: Option<String>,
    pub bcc_list: Option<String>,
    pub reply_to: Option<String>,
    pub subject: Option<String>,
    /// From `Priority` or `X-Priority`, whichever came last.
    pub priority: Option<Priority>,
    /// The `charset` parameter of the top-level `Content-Type`.
    pub charset: Option<String>,
    /// The top-level type is `multipart/mixed`, which usually means attachments.
    pub has_attachment_hint: bool,
    pub account_key: Option<String>,
    /// `X-Mozilla-Keys`: space-separated tag keys.
    pub keywords: Option<String>,
    pub mozilla_status: Option<String>,
    pub mozilla_status2: Option<String>,
    /// Berkeley mbox `Status:`.
    pub status: Option<String>,
}
// ANCHOR_END: parsed_headers

impl ParsedHeaders {
    /// The date to store: `Date`, else the first `Received` date, else
    /// `fallback` (the import time).
    #[must_use]
    pub fn date_or(&self, fallback: i64) -> i64 {
        self.date.or(self.received_date).unwrap_or(fallback)
    }
}
