use serde::Serialize;

use crate::{MessageRow, ThreadId};

/// One conversation for the reader: its subject and every message in it,
/// from every folder, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ThreadDetail {
    pub thread_id: ThreadId,
    /// The first message's subject, as the conversation is named.
    pub subject: Option<String>,
    pub messages: Vec<MessageRow>,
}
