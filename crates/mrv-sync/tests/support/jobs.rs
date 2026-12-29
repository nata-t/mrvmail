//! The prefetch job (9.8) over a [`Rig`], with the job row and context the
//! runner would give it.
use std::sync::Arc;

use mrv_jobs::{JobContext, JobRow, JobState, NoJobEvents, ProgressReporter};
use mrv_sync::{
    BackendSource, BodyService, MailBackend, NoSyncEvents, PREFETCH_JOB, PartCache, PrefetchJob,
    SyncEvents, UserActivity,
};
use mrv_types::{AccountId, CancelToken, JobId};

use super::Rig;

struct One(Arc<dyn MailBackend>);

impl BackendSource for One {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        Some(Arc::clone(&self.0))
    }
}

/// The prefetch job over `rig`, with no idle wait, and a job row and
/// context to run it with.
pub fn prefetch(rig: &Rig) -> (PrefetchJob, JobRow, JobContext) {
    let events: Arc<dyn SyncEvents> = Arc::new(NoSyncEvents);
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    let backends: Arc<dyn BackendSource> = Arc::new(One(backend));
    let bodies = Arc::new(BodyService::new(
        Arc::clone(&rig.store),
        Arc::clone(&backends),
        events,
        PartCache::new(rig.data_dir.path()),
    ));
    let job = PrefetchJob::new(
        Arc::clone(&rig.store),
        backends,
        bodies,
        Arc::new(UserActivity::default()),
    )
    .eager();
    (job, job_row(rig.folder.account), job_context(rig))
}

fn job_row(account: AccountId) -> JobRow {
    JobRow {
        id: JobId(1),
        kind: PREFETCH_JOB.into(),
        payload: format!("{{\"account\": {}}}", account.0),
        priority: 300,
        state: JobState::Running,
        attempts: 1,
        run_after: 0,
        progress_done: None,
        progress_total: None,
        last_error: None,
    }
}

fn job_context(rig: &Rig) -> JobContext {
    let writer = rig.store.writer().clone();
    let reporter = ProgressReporter::new(
        JobId(1),
        PREFETCH_JOB.into(),
        writer.clone(),
        Arc::new(NoJobEvents),
    );
    JobContext {
        job_id: JobId(1),
        kind: PREFETCH_JOB.into(),
        cancel: CancelToken::new(),
        writer,
        reporter: Arc::new(reporter),
    }
}
