use mrv_jobs::{JobContext, JobFuture, JobHandler, JobRow};
use mrv_store::{
    BlobHash, BodySummaryRow, count_missing_snippets, messages_missing_snippet, save_body_summary,
};
use mrv_types::MessageId;
use rayon::prelude::*;

use super::body_summary::body_summary;
use crate::{MailboxError, MailboxService};

/// The `jobs.kind` of the snippet and attachment backfill.
pub const BODY_SUMMARY_JOB: &str = "body_summary_backfill";

/// Messages summarized per transaction.
const BATCH: usize = 200;

impl MailboxService {
    // ANCHOR: summarize_missing
    /// Computes the snippet and attachments of up to `limit` stored messages
    /// that don't have them yet (imported before Phase 5) and saves them in
    /// one transaction. Returns how many it did; 0 means none are left. A
    /// message whose blob can't be read gets an empty summary, so it isn't
    /// tried forever.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read or written.
    pub async fn summarize_missing(&self, limit: usize) -> Result<usize, MailboxError> {
        let rows = self
            .readers()
            .read(move |conn| messages_missing_snippet(conn, limit))
            .await?;
        if rows.is_empty() {
            return Ok(0);
        }
        let blobs = self.blobs().clone();
        let summaries = tokio::task::spawn_blocking(move || {
            rows.into_par_iter()
                .map(|(id, hash)| (id, summarize_blob(&blobs, &hash)))
                .collect::<Vec<(MessageId, BodySummaryRow)>>()
        })
        .await
        .map_err(|error| MailboxError::Task(error.to_string()))?;
        let done = summaries.len();
        self.writer()
            .write(move |tx| {
                summaries
                    .iter()
                    .try_for_each(|(id, summary)| save_body_summary(tx, *id, summary))
            })
            .await?;
        Ok(done)
    }
    // ANCHOR_END: summarize_missing

    /// How many stored messages still need a summary.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read.
    pub async fn missing_summaries(&self) -> Result<u64, MailboxError> {
        Ok(self.readers().read(count_missing_snippets).await?)
    }
}

fn summarize_blob(blobs: &mrv_store::BlobStore, hash: &str) -> BodySummaryRow {
    let raw = hash
        .parse::<BlobHash>()
        .ok()
        .and_then(|hash| blobs.get(&hash).ok());
    raw.map_or_default(|raw| body_summary(&raw))
}

/// Runs [`MailboxService::summarize_missing`] until nothing is left,
/// reporting messages done out of those missing at the start.
pub struct BodySummaryJob {
    mailbox: MailboxService,
}

impl BodySummaryJob {
    #[must_use]
    pub fn new(mailbox: MailboxService) -> Self {
        Self { mailbox }
    }
}

impl JobHandler for BodySummaryJob {
    fn kind(&self) -> &'static str {
        BODY_SUMMARY_JOB
    }

    fn run(&self, _job: JobRow, ctx: JobContext) -> JobFuture<'_> {
        Box::pin(async move {
            let total = self
                .mailbox
                .missing_summaries()
                .await
                .map_err(|e| e.to_string())?;
            let mut done = 0;
            while !ctx.cancel.is_cancelled() {
                let batch = self
                    .mailbox
                    .summarize_missing(BATCH)
                    .await
                    .map_err(|e| e.to_string())?;
                if batch == 0 {
                    break;
                }
                done += batch as u64;
                ctx.progress(done.min(total), total).await;
            }
            Ok(())
        })
    }
}
