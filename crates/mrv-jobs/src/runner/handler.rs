use std::future::Future;
use std::pin::Pin;

use std::sync::Arc;

use mrv_store::WriterHandle;
use mrv_types::{CancelToken, JobId};

use crate::{JobRow, ProgressReporter};

/// What a handler's `run` returns: `Err` holds the message kept in
/// `jobs.last_error`.
pub type JobFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// What a running job can reach.
#[derive(Clone)]
pub struct JobContext {
    pub job_id: JobId,
    pub kind: String,
    /// Set when someone cancels the job; check it between units of work.
    pub cancel: CancelToken,
    pub writer: WriterHandle,
    pub reporter: Arc<ProgressReporter>,
}

impl JobContext {
    /// Reports progress (throttled; see [`ProgressReporter`]). A failure to
    /// save progress is logged, never fatal to the job.
    pub async fn progress(&self, done: u64, total: u64) {
        if let Err(error) = self.reporter.report(done, total).await {
            tracing::warn!(job = self.job_id.0, %error, "could not save job progress");
        }
    }
}

// ANCHOR: job_handler
/// Runs one kind of job, such as `import_mailbox`. A handler must be safe to
/// run again on the same job: after a crash or a failure, it is.
pub trait JobHandler: Send + Sync {
    /// The `jobs.kind` this handler runs.
    fn kind(&self) -> &'static str;
    /// Does the work. Returning `Err` retries the job after a back-off.
    fn run(&self, job: JobRow, ctx: JobContext) -> JobFuture<'_>;
}
// ANCHOR_END: job_handler
