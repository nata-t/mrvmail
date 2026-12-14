use mrv_types::JobId;

// ANCHOR: job_events
/// Where jobs announce progress and endings. `mrv-core` implements it on its
/// event bus as `CoreEvent::JobProgress` and `CoreEvent::JobFinished`; this
/// crate sits below the core and can't name those.
pub trait JobEvents: Send + Sync {
    fn job_progress(&self, job: JobRef<'_>, done: u64, total: u64);
    /// `error` is `None` when the job succeeded.
    fn job_finished(&self, job: JobRef<'_>, error: Option<&str>);
}

/// The job a report is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobRef<'a> {
    pub id: JobId,
    pub kind: &'a str,
}
// ANCHOR_END: job_events

/// Drops every report.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoJobEvents;

impl JobEvents for NoJobEvents {
    fn job_progress(&self, _: JobRef<'_>, _: u64, _: u64) {}
    fn job_finished(&self, _: JobRef<'_>, _: Option<&str>) {}
}
