use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use mrv_types::{CancelToken, JobId};

/// The cancel token of every job running right now.
#[derive(Debug, Default)]
pub struct RunningJobs(Mutex<HashMap<JobId, CancelToken>>);

impl RunningJobs {
    /// Registers a job as running and returns its token: an already
    /// cancelled one if the job was cancelled between being claimed and now.
    pub fn start(&self, id: JobId) -> CancelToken {
        self.lock().entry(id).or_default().clone()
    }

    pub fn finish(&self, id: JobId) {
        self.lock().remove(&id);
    }

    /// Asks a running job to stop. Returns whether it was running.
    pub fn cancel(&self, id: JobId) -> bool {
        self.lock().get(&id).map(CancelToken::cancel).is_some()
    }

    // ANCHOR: cancel_claimed
    /// Cancels a job a worker has claimed, whether or not it has started:
    /// between the claim and [`Self::start`] the job has no token yet, so a
    /// cancelled one waits for it, and the job stops as soon as it starts.
    pub fn cancel_claimed(&self, id: JobId) {
        self.lock().entry(id).or_default().cancel();
    }
    // ANCHOR_END: cancel_claimed

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<JobId, CancelToken>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_cancelled_before_it_starts_starts_cancelled() {
        let running = RunningJobs::default();
        running.cancel_claimed(JobId(4));
        assert!(running.start(JobId(4)).is_cancelled());
        running.finish(JobId(4));
        assert!(
            !running.start(JobId(4)).is_cancelled(),
            "a later run starts fresh"
        );
    }
}
