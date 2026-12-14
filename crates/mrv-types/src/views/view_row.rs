use serde::{Deserialize, Serialize};

use crate::{MessageId, ThreadId};

/// An open view in the core. The UI asks for windows of rows through it and
/// closes it when the list unmounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub struct ViewHandle(pub u32);

// ANCHOR: view_row
/// One row of a view's window. Row types only travel from the core to the
/// UI, so they are `Serialize` only: that keeps one TypeScript type per row
/// instead of separate read and write shapes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum ViewRow {
    Message(MessageRow),
    /// A thread collapsed to its newest message (threaded views).
    Thread(ThreadRow),
    /// The heading above a group (grouped views).
    GroupHeader(GroupHeaderRow),
}

/// What the message list needs to draw one message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct MessageRow {
    pub id: MessageId,
    pub thread_id: Option<ThreadId>,
    /// Unix milliseconds.
    pub date: i64,
    /// The whole `From` value.
    pub sender: Option<String>,
    /// What the sender column shows: the display name, or the bare address
    /// when the `From` value has none.
    pub sender_name: Option<String>,
    pub recipients: Option<String>,
    pub subject: Option<String>,
    pub snippet: Option<String>,
    /// `nsMsgMessageFlags` bits: read `0x1`, replied `0x2`, starred `0x4`.
    pub flags: u32,
    pub has_attachments: bool,
}

/// A thread in a threaded view, drawn from its newest message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ThreadRow {
    pub thread_id: ThreadId,
    pub newest: MessageRow,
    pub message_count: u32,
    pub unread_count: u32,
    pub expanded: bool,
}

/// The heading of a group: a date bucket such as `today`, a year, or the
/// shared subject, sender or recipients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GroupHeaderRow {
    pub key: String,
    pub message_count: u32,
}

/// A slice of a view: `rows` start at `offset`, out of `total` rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ViewWindow {
    pub offset: u32,
    pub rows: Vec<ViewRow>,
    pub total: u32,
}
// ANCHOR_END: view_row

#[cfg(test)]
#[path = "view_row_tests.rs"]
mod tests;
