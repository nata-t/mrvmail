//! List snippets for messages whose bodies aren't downloaded yet: a
//! low-priority durable job (`sync.snippets`) fetches the start of each
//! body, 50 messages per command, and stores the snippet the Phase 4 ingest
//! would have made. The preview is Thunderbird's `kBodyStart` idea.
use std::sync::Arc;

use mrv_jobs::{JobContext, JobFuture, JobHandler, JobRow};
use mrv_store::{Store, headers_missing_snippet, set_snippet};
use mrv_types::{AccountId, UidSet};
use serde::Deserialize;

use super::{LocalFolder, SyncFolder};
use crate::{MailBackend, SyncError};

/// The `jobs.kind` of the snippet fill.
pub const SNIPPETS_JOB: &str = "sync.snippets";

/// Messages per `UID FETCH`.
pub const PREVIEW_BATCH: usize = 50;

/// Body bytes fetched per message; the snippet keeps 200 characters.
pub const PREVIEW_BYTES: u32 = 2_048;

/// Where a job finds the server of an account: the supervisors own the
/// backends, and this crate doesn't know how they are kept.
pub trait BackendSource: Send + Sync {
    fn backend(&self, account: AccountId) -> Option<Arc<dyn MailBackend>>;
}

// ANCHOR: fill_snippets
/// One pass over a folder: the newest `PREVIEW_BATCH` header-only
/// messages without a snippet get one from the first bytes of their body.
/// A message the server no longer has, or whose preview yields no text,
/// gets an empty snippet, so it isn't asked for again. Returns how many
/// messages were handled; 0 means the folder is done.
///
/// # Errors
///
/// [`SyncError::Backend`] when the fetch fails, [`SyncError::Store`] when a
/// read or write does.
pub async fn fill_snippets(
    backend: &dyn MailBackend,
    store: &Arc<Store>,
    folder: &SyncFolder,
) -> Result<usize, SyncError> {
    let folder_id = folder.id;
    let missing = store
        .readers()
        .read(move |conn| headers_missing_snippet(conn, folder_id, PREVIEW_BATCH))
        .await?;
    if missing.is_empty() {
        return Ok(0);
    }
    let uids: UidSet = missing.iter().map(|(_, uid)| *uid).collect();
    let previews = backend
        .fetch_previews(&folder.path, &uids, PREVIEW_BYTES)
        .await?;
    let snippets: Vec<_> = missing
        .iter()
        .map(|(id, uid)| {
            let preview = previews.iter().find(|p| p.uid == *uid);
            let snippet = preview.map_or_default(|p| mrv_mailbox::body_summary(&p.raw).snippet);
            (*id, snippet)
        })
        .collect();
    let done = snippets.len();
    store
        .writer()
        .write(move |tx| {
            snippets
                .iter()
                .try_for_each(|(id, snippet)| set_snippet(tx, *id, snippet))
        })
        .await?;
    Ok(done)
}
// ANCHOR_END: fill_snippets

/// The job's payload: which account to fill.
#[derive(Debug, Deserialize)]
struct Payload {
    account: AccountId,
}

/// Runs [`fill_snippets`] over every synced folder of the account until
/// nothing is left. Enqueued after each header sync (9.9.1).
pub struct SnippetsJob {
    store: Arc<Store>,
    backends: Arc<dyn BackendSource>,
}

impl SnippetsJob {
    #[must_use]
    pub fn new(store: Arc<Store>, backends: Arc<dyn BackendSource>) -> Self {
        Self { store, backends }
    }

    async fn run_account(&self, account: AccountId, ctx: &JobContext) -> Result<(), String> {
        let Some(backend) = self.backends.backend(account) else {
            return Err(format!("account {} has no server", account.0));
        };
        let folders = self
            .store
            .readers()
            .read(move |conn| LocalFolder::load_all(conn, account))
            .await
            .map_err(|e| e.to_string())?;
        let synced = folders.into_iter().filter_map(|folder| {
            Some(SyncFolder {
                id: folder.id,
                account,
                path: folder.remote_path?,
            })
        });
        let mut done = 0;
        for folder in synced {
            while !ctx.cancel.is_cancelled() {
                let filled = fill_snippets(backend.as_ref(), &self.store, &folder)
                    .await
                    .map_err(|e| e.to_string())?;
                if filled == 0 {
                    break;
                }
                done += filled as u64;
                ctx.progress(done, 0).await;
            }
        }
        Ok(())
    }
}

impl JobHandler for SnippetsJob {
    fn kind(&self) -> &'static str {
        SNIPPETS_JOB
    }

    fn run(&self, job: JobRow, ctx: JobContext) -> JobFuture<'_> {
        Box::pin(async move {
            let payload: Payload = serde_json::from_str(&job.payload).map_err(|e| e.to_string())?;
            self.run_account(payload.account, &ctx).await
        })
    }
}

#[cfg(test)]
#[path = "snippets_tests.rs"]
mod tests;
