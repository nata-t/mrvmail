use std::future::Future;
use std::pin::Pin;

use mrv_store::WriterHandle;
use mrv_types::{CancelToken, JobId};

use crate::JobRow;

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
