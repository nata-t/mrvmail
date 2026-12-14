use std::collections::BTreeSet;

use mrv_store::WriterHandle;
use mrv_types::{AccountId, FolderId, MessageId};

use super::commit::{ChunkResult, commit_chunk};
use super::{LocationInput, PreparedMessage};
use crate::{MailboxError, MailboxEvents};

/// Messages per write transaction: big enough to amortize the commit, small
/// enough that a flag change waits at most one chunk (decision 0015).
pub const CHUNK_SIZE: usize = 1_000;

/// What a commit did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IngestReport {
    /// New message rows, in input order.
    pub ingested: Vec<MessageId>,
    /// Messages whose bytes were already in their folder.
    pub skipped: usize,
    /// Folders whose counts changed.
    pub folders: Vec<FolderId>,
}

/// Prepared messages waiting to be written for one account.
#[derive(Debug, Clone)]
pub struct IngestBatch {
    account_id: AccountId,
    items: Vec<(PreparedMessage, LocationInput)>,
}

impl IngestBatch {
    #[must_use]
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            items: Vec::new(),
        }
    }

    /// Adds one message and where it goes.
    pub fn push(&mut self, message: PreparedMessage, location: LocationInput) {
        self.items.push((message, location));
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    // ANCHOR: commit
    /// Writes the batch, [`CHUNK_SIZE`] messages per transaction, then
    /// announces the new messages and the changed folder counts. A failed
    /// chunk rolls back alone; chunks before it stay committed.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if a write fails.
    pub async fn commit(
        self,
        writer: &WriterHandle,
        events: &dyn MailboxEvents,
    ) -> Result<IngestReport, MailboxError> {
        let mut report = IngestReport::default();
        let mut folders = BTreeSet::new();
        let mut items = self.items;
        while !items.is_empty() {
            let rest = items.split_off(items.len().min(CHUNK_SIZE));
            let chunk = std::mem::replace(&mut items, rest);
            let account = self.account_id;
            let done: ChunkResult = writer
                .write(move |tx| commit_chunk(tx, account, chunk))
                .await?;
            report.ingested.extend(done.ingested);
            report.skipped += done.skipped;
            folders.extend(done.folders);
        }
        report.folders = folders.into_iter().collect();
        if !report.ingested.is_empty() {
            events.messages_ingested(&report.ingested);
            events.folder_counts_changed(&report.folders);
        }
        Ok(report)
    }
    // ANCHOR_END: commit
}
