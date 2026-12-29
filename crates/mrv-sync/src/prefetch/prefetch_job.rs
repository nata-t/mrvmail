//! The durable `sync.prefetch` job: one account's header-only messages,
//! folder by folder in prefetch order, downloaded in groups while the
//! user is idle and nobody is waiting for a body.
use std::sync::Arc;
use std::time::Duration;

use mrv_jobs::{JobContext, JobFuture, JobHandler, JobRow};
use mrv_store::{SettingScope, Store, get_setting, headers_without_body};
use mrv_types::{AccountId, FolderId, MessageId};
use serde::Deserialize;

use super::activity::{IDLE_AFTER, UserActivity};
use super::{
    Candidate, DEFAULT_GROUP_BYTES, PrefetchSettings, Queue, folder_rank, is_excluded, next_group,
    sort_candidates,
};
use crate::bodies::{BodyPriority, BodyService};
use crate::folder_sync::LocalFolder;
use crate::{BackendSource, SyncError};

/// The `jobs.kind` of the body prefetch.
pub const PREFETCH_JOB: &str = "sync.prefetch";

/// How often the job looks again while it has to wait.
const POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Deserialize)]
struct Payload {
    account: AccountId,
}

/// Downloads bodies for offline use (`nsAutoSyncManager`).
pub struct PrefetchJob {
    store: Arc<Store>,
    backends: Arc<dyn BackendSource>,
    bodies: Arc<BodyService>,
    activity: Arc<UserActivity>,
    /// How long the user must have been idle; `IDLE_AFTER` in the app.
    idle_after: Duration,
}

impl PrefetchJob {
    #[must_use]
    pub fn new(
        store: Arc<Store>,
        backends: Arc<dyn BackendSource>,
        bodies: Arc<BodyService>,
        activity: Arc<UserActivity>,
    ) -> Self {
        Self {
            store,
            backends,
            bodies,
            activity,
            idle_after: IDLE_AFTER,
        }
    }

    /// For tests: no idle wait at all.
    #[must_use]
    pub fn eager(mut self) -> Self {
        self.idle_after = Duration::ZERO;
        self
    }

    // ANCHOR: allowed
    /// Whether the job may download now: the user idle long enough, nobody
    /// waiting for a body (`Pause`), and the account connected.
    #[must_use]
    pub fn allowed(&self, account: AccountId) -> bool {
        let idle = self
            .activity
            .idle_for()
            .is_some_and(|idle| idle >= self.idle_after);
        idle && self.bodies.interactive_in_flight() == 0 && self.backends.backend(account).is_some()
    }
    // ANCHOR_END: allowed

    async fn settings(&self, account: AccountId) -> Result<Option<PrefetchSettings>, SyncError> {
        let scope = SettingScope::Account(account);
        let (enabled, age, size) = self
            .store
            .readers()
            .read(move |conn| {
                let read = |key: &str| get_setting(conn, &scope, key);
                Ok((
                    read("sync.prefetch_enabled")?,
                    read("sync.prefetch_max_age_days")?,
                    read("sync.prefetch_max_message_kb")?,
                ))
            })
            .await?;
        if enabled.as_deref() == Some("false") {
            return Ok(None);
        }
        let number = |text: Option<String>| text.and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        Ok(Some(PrefetchSettings {
            max_age_days: number(age),
            max_message_kb: number(size),
            now: mrv_mailbox::unix_now(),
        }))
    }

    /// The account's synced folders, Inbox first, Junk and Trash last.
    async fn folders(&self, account: AccountId) -> Result<Vec<FolderId>, SyncError> {
        let mut folders = self
            .store
            .readers()
            .read(move |conn| LocalFolder::load_all(conn, account))
            .await?;
        folders.retain(|folder| folder.remote_path.is_some());
        folders.sort_by_key(|folder| (folder_rank(folder.flags), folder.id));
        Ok(folders.into_iter().map(|folder| folder.id).collect())
    }

    async fn candidates(
        &self,
        folder: FolderId,
        settings: &PrefetchSettings,
    ) -> Result<Queue, SyncError> {
        let rows = self
            .store
            .readers()
            .read(move |conn| headers_without_body(conn, folder))
            .await?;
        let mut candidates: Vec<Candidate> = rows
            .into_iter()
            .map(|row| Candidate {
                message: row.message,
                folder,
                uid: row.uid,
                date: row.date,
                size: row.size,
                flags: row.flags,
            })
            .filter(|candidate| !is_excluded(candidate, settings))
            .collect();
        sort_candidates(&mut candidates);
        Ok(Queue::new(candidates))
    }

    // ANCHOR: run_folder
    /// Downloads one folder's candidates group by group. A group that fails
    /// is retried `GROUP_RETRY_COUNT` times, then skipped. Returns how many
    /// messages were fetched; `None` when the job was cancelled.
    async fn run_folder(
        &self,
        account: AccountId,
        mut queue: Queue,
        ctx: &JobContext,
    ) -> Option<u64> {
        let mut done = 0;
        while let Some(group) = next_group(&mut queue, DEFAULT_GROUP_BYTES, &|_| false) {
            if !self.wait_until_allowed(account, ctx).await {
                return None;
            }
            match self.fetch_group(&group.messages).await {
                Ok(()) => {
                    done += group.messages.len() as u64;
                    ctx.progress(done, 0).await;
                }
                Err(error) => {
                    tracing::info!(account = account.0, %error, "a prefetch group failed");
                    if !queue.retry_current() {
                        tracing::warn!(account = account.0, "a prefetch group was skipped");
                    }
                }
            }
        }
        Some(done)
    }
    // ANCHOR_END: run_folder

    async fn fetch_group(&self, messages: &[MessageId]) -> Result<(), SyncError> {
        for message in messages {
            self.bodies
                .ensure_body(*message, BodyPriority::Background)
                .await?;
        }
        Ok(())
    }

    /// Waits for `allowed`; `false` when the job was cancelled meanwhile.
    async fn wait_until_allowed(&self, account: AccountId, ctx: &JobContext) -> bool {
        while !self.allowed(account) {
            if ctx.cancel.is_cancelled() {
                return false;
            }
            tokio::time::sleep(POLL).await;
        }
        !ctx.cancel.is_cancelled()
    }

    async fn run_account(&self, account: AccountId, ctx: &JobContext) -> Result<(), SyncError> {
        let Some(settings) = self.settings(account).await? else {
            return Ok(());
        };
        for folder in self.folders(account).await? {
            // A folder deleted meanwhile has no rows left (`test_autosync_stops.js`).
            let queue = self.candidates(folder, &settings).await?;
            if self.run_folder(account, queue, ctx).await.is_none() {
                return Ok(());
            }
        }
        Ok(())
    }
}

impl JobHandler for PrefetchJob {
    fn kind(&self) -> &'static str {
        PREFETCH_JOB
    }

    fn run(&self, job: JobRow, ctx: JobContext) -> JobFuture<'_> {
        Box::pin(async move {
            let payload: Payload = serde_json::from_str(&job.payload).map_err(|e| e.to_string())?;
            match self.run_account(payload.account, &ctx).await {
                // An account removed mid-run (`test_autosync_stops.js`) is done, not failed.
                Ok(()) | Err(SyncError::NoBackend(_)) => Ok(()),
                Err(error) => Err(error.to_string()),
            }
        })
    }
}
