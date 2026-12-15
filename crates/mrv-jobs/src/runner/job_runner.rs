use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use mrv_store::{StoreError, WriterHandle};
use mrv_types::{CancelToken, JobId};
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use super::worker::{Shared, worker_loop};
use super::{Clock, JobHandler, RunningJobs, SystemClock};
use crate::{JobEvents, JobState, NewJob, NoJobEvents, cancel_job, enqueue, recover_running};

/// How the runner behaves.
#[derive(Clone)]
pub struct RunnerConfig {
    pub workers: usize,
    /// How long an idle worker waits before looking again, for jobs whose
    /// `run_after` has passed. A new job wakes workers at once.
    pub idle_poll: Duration,
    pub clock: Arc<dyn Clock>,
    /// Where progress and endings are announced.
    pub events: Arc<dyn JobEvents>,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            workers: default_workers(),
            idle_poll: Duration::from_secs(1),
            clock: Arc::new(SystemClock),
            events: Arc::new(NoJobEvents),
        }
    }
}

/// One worker per CPU but one, and at least one, so jobs never take every
/// core from the UI (02-architecture).
#[must_use]
pub fn default_workers() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1))
}

// ANCHOR: job_runner
/// Claims jobs and runs them with the handler for their kind.
pub struct JobRunner {
    shared: Arc<Shared>,
    workers: Vec<JoinHandle<()>>,
}

impl JobRunner {
    /// Puts jobs cut off by the last quit back in the queue, then starts the
    /// workers.
    ///
    /// # Errors
    ///
    /// [`StoreError`] if recovery can't be written.
    pub async fn start(
        writer: WriterHandle,
        handlers: Vec<Arc<dyn JobHandler>>,
        config: RunnerConfig,
    ) -> Result<Self, StoreError> {
        let now = config.clock.now();
        writer.write(move |tx| recover_running(tx, now)).await?;
        let handlers: HashMap<&'static str, Arc<dyn JobHandler>> =
            handlers.into_iter().map(|h| (h.kind(), h)).collect();
        let shared = Arc::new(Shared {
            writer,
            handlers,
            running: RunningJobs::default(),
            wake: Notify::new(),
            stop: CancelToken::new(),
            idle_poll: config.idle_poll,
            clock: config.clock,
            events: config.events,
        });
        let workers = (0..config.workers.max(1))
            .map(|_| tokio::spawn(worker_loop(Arc::clone(&shared))))
            .collect();
        Ok(Self { shared, workers })
    }
    // ANCHOR_END: job_runner

    /// Adds a job and wakes a worker.
    ///
    /// # Errors
    ///
    /// [`StoreError`] if the job can't be written.
    pub async fn enqueue(
        &self,
        kind: &'static str,
        payload: String,
        priority: i64,
    ) -> Result<JobId, StoreError> {
        let now = self.shared.clock.now();
        let id = self
            .shared
            .writer
            .write(move |tx| {
                enqueue(
                    tx,
                    &NewJob {
                        kind,
                        payload: &payload,
                        priority,
                        run_after: now,
                    },
                    now,
                )
            })
            .await?;
        self.shared.wake.notify_waiters();
        Ok(id)
    }

    /// Cancels a job: a running one is asked to stop and then marked
    /// cancelled; a queued one is marked cancelled at once. Returns whether
    /// there was anything to cancel.
    ///
    /// # Errors
    ///
    /// [`StoreError`] if the job can't be updated.
    pub async fn cancel(&self, id: JobId) -> Result<bool, StoreError> {
        if self.shared.running.cancel(id) {
            return Ok(true);
        }
        let now = self.shared.clock.now();
        let before = self
            .shared
            .writer
            .write(move |tx| cancel_job(tx, id, now))
            .await?;
        // Claimed but not started yet: its worker will find a cancelled token.
        if before == Some(JobState::Running) {
            self.shared.running.cancel_claimed(id);
        }
        Ok(before.is_some())
    }

    /// Stops the workers once their current jobs finish.
    pub async fn shutdown(mut self) {
        self.stop();
        for worker in std::mem::take(&mut self.workers) {
            let _ = worker.await;
        }
    }

    fn stop(&self) {
        self.shared.stop.cancel();
        self.shared.wake.notify_waiters();
    }
}

/// Dropping the runner stops its workers too, without waiting for them: a
/// job cut off this way runs again after the next start.
impl Drop for JobRunner {
    fn drop(&mut self) {
        self.stop();
    }
}
