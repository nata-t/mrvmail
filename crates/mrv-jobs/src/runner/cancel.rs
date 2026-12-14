use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use mrv_types::{CancelToken, JobId};

/// The cancel token of every job running right now.
#[derive(Debug, Default)]
pub struct RunningJobs(Mutex<HashMap<JobId, CancelToken>>);

impl RunningJobs {
    /// Registers a job as running and returns its token.
    pub fn start(&self, id: JobId) -> CancelToken {
        let token = CancelToken::new();
        self.lock().insert(id, token.clone());
        token
    }

    pub fn finish(&self, id: JobId) {
        self.lock().remove(&id);
    }

    /// Asks a running job to stop. Returns whether it was running.
    pub fn cancel(&self, id: JobId) -> bool {
        self.lock().get(&id).map(CancelToken::cancel).is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<JobId, CancelToken>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
