use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use mrv_store::WriterHandle;
use mrv_types::{CancelToken, JobId};
use tokio::sync::Notify;

use super::{Clock, JobContext, JobHandler, RunningJobs};
use crate::{JobEvents, JobRow, ProgressReporter, claim_next, complete, fail, mark_cancelled};

/// What every worker shares.
pub struct Shared {
    pub writer: WriterHandle,
    pub handlers: HashMap<&'static str, Arc<dyn JobHandler>>,
    pub running: RunningJobs,
    pub wake: Notify,
    pub stop: CancelToken,
    pub idle_poll: Duration,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn JobEvents>,
}

// ANCHOR: worker_loop
/// Claims and runs jobs until the runner stops. With nothing to do it waits
/// for a new job or the idle poll, whichever comes first.
pub async fn worker_loop(shared: Arc<Shared>) {
    while !shared.stop.is_cancelled() {
        match claim(&shared).await {
            Some(job) => run_one(&shared, job).await,
            None => idle(&shared).await,
        }
    }
}
// ANCHOR_END: worker_loop

/// The next job, or `None` when there is none (or the claim failed, which
/// is logged and retried after the idle poll).
async fn claim(shared: &Shared) -> Option<JobRow> {
    let now = shared.clock.now();
    shared
        .writer
        .write(move |tx| claim_next(tx, now))
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not claim a job"))
        .ok()
        .flatten()
}

async fn idle(shared: &Shared) {
    let wake = shared.wake.notified();
    tokio::select! {
        () = wake => {}
        () = tokio::time::sleep(shared.idle_poll) => {}
    }
}

/// How a run ended.
enum Outcome {
    Done,
    Failed(String),
    Cancelled,
}

// ANCHOR: run_one
/// Runs one claimed job and records how it ended: done, retried after a
/// failure, or cancelled. A job of a kind nobody handles fails like any
/// other, so it ends up failed with a clear error instead of running forever.
async fn run_one(shared: &Shared, job: JobRow) {
    let id = job.id;
    let cancel = shared.running.start(id);
    let kind = job.kind.clone();
    let reporter = ProgressReporter::new(
        id,
        kind.clone(),
        shared.writer.clone(),
        Arc::clone(&shared.events),
    );
    let ctx = JobContext {
        job_id: id,
        kind: kind.clone(),
        cancel: cancel.clone(),
        writer: shared.writer.clone(),
        reporter: Arc::new(reporter),
    };
    let result = match shared.handlers.get(job.kind.as_str()) {
        Some(handler) => handler.run(job, ctx).await,
        None => Err(format!("no handler for job kind `{}`", job.kind)),
    };
    shared.running.finish(id);
    let outcome = match result {
        _ if cancel.is_cancelled() => Outcome::Cancelled,
        Ok(()) => Outcome::Done,
        Err(error) => Outcome::Failed(error),
    };
    record(shared, id, &outcome).await;
    let error = match &outcome {
        Outcome::Done => None,
        Outcome::Cancelled => Some(crate::CANCELLED),
        Outcome::Failed(error) => Some(error.as_str()),
    };
    let job = crate::JobRef { id, kind: &kind };
    shared.events.job_finished(job, error);
}
// ANCHOR_END: run_one

async fn record(shared: &Shared, id: JobId, outcome: &Outcome) {
    let now = shared.clock.now();
    let written = match outcome {
        Outcome::Done => shared.writer.write(move |tx| complete(tx, id, now)).await,
        Outcome::Cancelled => {
            shared
                .writer
                .write(move |tx| mark_cancelled(tx, id, now).map(drop))
                .await
        }
        Outcome::Failed(error) => {
            tracing::warn!(job = id.0, %error, "job failed");
            let error = error.clone();
            shared
                .writer
                .write(move |tx| fail(tx, id, &error, now).map(drop))
                .await
        }
    };
    if let Err(error) = written {
        tracing::warn!(job = id.0, %error, "could not record how a job ended");
    }
}
