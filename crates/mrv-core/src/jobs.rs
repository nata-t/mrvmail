use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use mrv_import::{IMPORT_JOB, ImportJobHandler};
use mrv_jobs::{JobHandler, JobRunner, RunnerConfig, list_jobs};
use mrv_mailbox::{BODY_SUMMARY_JOB, BodySummaryJob};
use mrv_sync::{BackendSource, PREFETCH_JOB, PrefetchJob};
use mrv_types::{AccountId, ImportSource, JobId, JobSummary};

use crate::{Core, CoreError, CoreEvent};

/// Imports run before routine work that later phases add (indexing, prefetch).
const IMPORT_PRIORITY: i64 = 100;

/// Filling in snippets is routine work: it waits behind imports.
const BACKFILL_PRIORITY: i64 = 200;

/// Body prefetch runs behind everything else (`nsAutoSyncManager` works
/// only when the app is idle).
const PREFETCH_PRIORITY: i64 = 300;

// ANCHOR: core_jobs
impl Core {
    /// Starts the job runner, which first puts jobs cut off by the last quit
    /// back in the queue. Other job calls start it too; the app calls this at
    /// launch so an interrupted import resumes without waiting for one.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if recovery can't be written.
    pub async fn start_jobs(&self) -> Result<(), CoreError> {
        self.jobs().await.map(drop)
    }

    /// Queues an import and returns its job. Progress arrives as
    /// `CoreEvent::JobProgress` (in bytes), the end as `CoreEvent::JobFinished`.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the job can't be written.
    pub async fn start_import(&self, source: &ImportSource) -> Result<JobId, CoreError> {
        let payload = serde_json::to_string(source).map_err(CoreError::Payload)?;
        let jobs = self.jobs().await?;
        Ok(jobs.enqueue(IMPORT_JOB, payload, IMPORT_PRIORITY).await?)
    }

    /// Cancels a queued or running job. Work a running job already committed
    /// stays. Returns whether there was anything to cancel.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the job can't be updated.
    pub async fn cancel_job(&self, id: JobId) -> Result<bool, CoreError> {
        Ok(self.jobs().await?.cancel(id).await?)
    }

    /// Every job, newest first, or only the queued and running ones.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the jobs can't be read.
    pub async fn list_jobs(&self, active_only: bool) -> Result<Vec<JobSummary>, CoreError> {
        let rows = self
            .store
            .readers()
            .read(move |conn| list_jobs(conn, active_only))
            .await?;
        Ok(rows.iter().map(mrv_jobs::JobRow::summary).collect())
    }

    async fn jobs(&self) -> Result<&JobRunner, CoreError> {
        let start = || async {
            let handlers: Vec<Arc<dyn JobHandler>> = vec![
                Arc::new(ImportJobHandler::new(self.mailbox.clone())),
                Arc::new(BodySummaryJob::new(self.mailbox.clone())),
                Arc::new(PrefetchJob::new(
                    Arc::clone(&self.store),
                    Arc::clone(self.sync()) as Arc<dyn BackendSource>,
                    Arc::clone(self.bodies()),
                    Arc::clone(&self.activity),
                )),
            ];
            let config = RunnerConfig {
                events: Arc::new(self.events.clone()),
                ..RunnerConfig::default()
            };
            JobRunner::start(self.store.writer().clone(), handlers, config).await
        };
        let runner = self.jobs.get_or_try_init(start).await?;
        self.queue_backfill(runner).await?;
        Ok(runner)
    }

    /// Queues the prefetch after each account pass (`AccountSynced`) for as
    /// long as the core lives. The app spawns this on its runtime next to
    /// the supervisors; nothing runs until it is polled.
    pub fn follow_sync_for_prefetch(self: &Arc<Self>) -> impl Future<Output = ()> + Send + 'static {
        let core = Arc::clone(self);
        let mut events = self.events.subscribe();
        async move {
            while let Ok(event) = events.recv().await {
                let CoreEvent::AccountSynced { account } = event else {
                    continue;
                };
                if let Err(error) = core.queue_prefetch(account).await {
                    tracing::warn!(account = account.0, %error, "couldn't queue the body prefetch");
                }
            }
        }
    }

    // ANCHOR: queue_prefetch
    /// Queues the body prefetch for an account unless one is already
    /// queued or running; the sync loop calls it after each header sync.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the jobs can't be read or written.
    pub async fn queue_prefetch(&self, account: AccountId) -> Result<(), CoreError> {
        let runner = self.jobs().await?;
        let payload = format!("{{\"account\":{}}}", account.0);
        let active = self
            .store
            .readers()
            .read(|conn| list_jobs(conn, true))
            .await?;
        let queued = active
            .iter()
            .any(|job| job.kind == PREFETCH_JOB && job.payload == payload);
        if !queued {
            runner
                .enqueue(PREFETCH_JOB, payload, PREFETCH_PRIORITY)
                .await?;
        }
        Ok(())
    }
    // ANCHOR_END: queue_prefetch

    // ANCHOR: queue_backfill
    /// Queues the snippet backfill once per run while stored messages lack a
    /// snippet (they were imported before snippets existed) and no backfill
    /// is already queued.
    async fn queue_backfill(&self, runner: &JobRunner) -> Result<(), CoreError> {
        if self.backfill_checked.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        if self.mailbox.missing_summaries().await? == 0 {
            return Ok(());
        }
        let active = self
            .store
            .readers()
            .read(|conn| list_jobs(conn, true))
            .await?;
        if active.iter().all(|job| job.kind != BODY_SUMMARY_JOB) {
            runner
                .enqueue(BODY_SUMMARY_JOB, "{}".to_owned(), BACKFILL_PRIORITY)
                .await?;
        }
        Ok(())
    }
    // ANCHOR_END: queue_backfill
}
// ANCHOR_END: core_jobs
