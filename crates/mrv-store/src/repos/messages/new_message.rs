use mrv_types::{AccountId, FolderId, MessageFlags, MessageId, ThreadId};

/// How much of a message is stored locally (`messages.body_state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyState {
    None = 0,
    /// Only the header fields, as a server sync delivers them first.
    Headers = 1,
    Partial = 2,
    /// The raw message is in the blob store.
    Full = 3,
}

/// One message's database fields, already parsed and decoded. Owned, so it
/// can be prepared on another thread and moved into a write job.
#[derive(Debug, Clone)]
pub struct NewMessage {
    pub account_id: AccountId,
    pub rfc_message_id: Option<String>,
    pub thread_id: Option<ThreadId>,
    /// Unix seconds: the Date header, or a fallback.
    pub date: i64,
    /// Unix seconds: when this copy arrived here.
    pub received_at: i64,
    pub sender: Option<String>,
    pub sender_name: Option<String>,
    pub recipients: Option<String>,
    pub cc_list: Option<String>,
    pub bcc_list: Option<String>,
    pub reply_to: Option<String>,
    pub subject: Option<String>,
    /// The subject with reply prefixes stripped.
    pub subject_key: Option<String>,
    pub size: u64,
    pub flags: MessageFlags,
    pub priority: Option<u8>,
    pub has_attachments: bool,
    pub body_state: BodyState,
    /// Hex blake3 of the raw message, `None` until it is downloaded.
    pub blob_hash: Option<String>,
}

/// Where a message lives: one row per folder (or Gmail label).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub message_id: MessageId,
    pub folder_id: FolderId,
    /// The server's UID, `None` for local folders.
    pub remote_uid: Option<u32>,
    pub modseq: Option<u64>,
}
