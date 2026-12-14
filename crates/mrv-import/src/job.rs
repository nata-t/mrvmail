//! Imports as background jobs, so they survive quitting the app and report
//! progress to the UI.

use mrv_jobs::{JobContext, JobFuture, JobHandler, JobRow};
use mrv_mailbox::MailboxService;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::{ImportProgress, ImportSource, ProgressSink, import};

/// The `jobs.kind` of an import; its payload is an [`ImportSource`] as JSON.
pub const IMPORT_JOB: &str = "import_mailbox";

// ANCHOR: import_job_handler
/// Runs `import_mailbox` jobs. Running one again is safe: messages already in
/// their folder are skipped, so a job cut off midway carries on.
pub struct ImportJobHandler {
    mailbox: MailboxService,
}

impl ImportJobHandler {
    #[must_use]
    pub fn new(mailbox: MailboxService) -> Self {
        Self { mailbox }
    }
}

impl JobHandler for ImportJobHandler {
    fn kind(&self) -> &'static str {
        IMPORT_JOB
    }

    fn run(&self, job: JobRow, ctx: JobContext) -> JobFuture<'_> {
        Box::pin(async move {
            let source: ImportSource = serde_json::from_str(&job.payload)
                .map_err(|error| format!("not an import source: {error}"))?;
            let (sink, forwarding) = forward_progress(ctx.clone());
            let result = import(&self.mailbox, &source, &sink, &ctx.cancel).await;
            drop(sink);
            let _ = forwarding.await;
            result.map(drop).map_err(|error| error.to_string())
        })
    }
}
// ANCHOR_END: import_job_handler

/// The import reports progress from inside its loop and can't wait there, so
/// it drops the latest value in a watch channel; a task passes values on to
/// the job (which throttles them). The last value always arrives.
fn forward_progress(ctx: JobContext) -> (WatchSink, JoinHandle<()>) {
    let (tx, mut rx) = watch::channel(ImportProgress::default());
    let task = tokio::spawn(async move {
        while rx.changed().await.is_ok() {
            let progress = *rx.borrow_and_update();
            ctx.progress(progress.bytes_done, progress.bytes_total)
                .await;
        }
    });
    (WatchSink(tx), task)
}

struct WatchSink(watch::Sender<ImportProgress>);

impl ProgressSink for WatchSink {
    fn progress(&self, progress: ImportProgress) {
        self.0.send_replace(progress);
    }
}
