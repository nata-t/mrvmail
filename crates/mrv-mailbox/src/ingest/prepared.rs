use mrv_mime::ParsedHeaders;
use mrv_store::{BodyState, BodySummaryRow};
use mrv_types::{FolderId, MessageFlags};

/// Settings shared by every message in an import.
#[derive(Debug, Clone, Default)]
pub struct PrepareContext {
    /// `threading.localized_re`: extra reply prefixes such as `AW`.
    pub localized_re: Vec<String>,
    /// When these copies arrived here (Unix seconds). Also the date of last
    /// resort for a message with no date anywhere.
    pub received_at: i64,
}

/// One raw message and what its source knew about it outside the headers.
#[derive(Debug, Clone, Default)]
pub struct RawMessage {
    pub raw: Vec<u8>,
    /// A date to use when the headers have none, such as the mbox separator's.
    pub fallback_date: Option<i64>,
    /// Flags from the source, such as maildir's `:2,S`.
    pub flags: MessageFlags,
}

// ANCHOR: prepared_message
/// One message, parsed and with its raw bytes already in the blob store, ready
/// to become rows. Everything here is owned so it can cross threads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedMessage {
    pub rfc_message_id: Option<String>,
    pub references: Vec<String>,
    pub date: i64,
    pub received_at: i64,
    pub sender: Option<String>,
    pub sender_name: Option<String>,
    pub recipients: Option<String>,
    pub cc_list: Option<String>,
    pub bcc_list: Option<String>,
    pub reply_to: Option<String>,
    pub subject: Option<String>,
    pub subject_key: String,
    pub size: u64,
    pub flags: MessageFlags,
    pub priority: Option<u8>,
    pub has_attachments: bool,
    /// Tag keys from `X-Mozilla-Keys`.
    pub keywords: Vec<String>,
    pub body_state: BodyState,
    /// Hex blake3 of the raw bytes; `None` when only headers are known.
    pub blob_hash: Option<String>,
    /// Snippet and attachments from the body; `None` when only headers are
    /// known.
    pub summary: Option<BodySummaryRow>,
}
// ANCHOR_END: prepared_message

impl From<Vec<u8>> for RawMessage {
    /// A message with nothing known beyond its bytes.
    fn from(raw: Vec<u8>) -> Self {
        Self {
            raw,
            fallback_date: None,
            flags: MessageFlags::empty(),
        }
    }
}

/// A message a server described before sending its body: parsed headers,
/// the server's flags and keywords, and the full message size.
#[derive(Debug, Clone, Default)]
pub struct HeaderOnlyMessage {
    pub headers: ParsedHeaders,
    pub flags: MessageFlags,
    pub keywords: Vec<String>,
    pub size: u64,
    /// The server's arrival date (IMAP `INTERNALDATE`), used when the
    /// headers have no `Date` (`test_missingDateUsesReceived.js`).
    pub fallback_date: Option<i64>,
}

/// Where an ingested message goes. Local import has no UID or modseq.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationInput {
    pub folder: FolderId,
    pub remote_uid: Option<u32>,
    pub modseq: Option<u64>,
}

impl LocationInput {
    /// A folder on this machine.
    #[must_use]
    pub fn local(folder: FolderId) -> Self {
        Self {
            folder,
            remote_uid: None,
            modseq: None,
        }
    }
}
