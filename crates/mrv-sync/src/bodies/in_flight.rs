//! Counting the readers waiting for a body, so the prefetch job can step
//! aside (`nsAutoSyncManager::Pause`).
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts an interactive request while it runs.
pub(super) struct InFlight<'a>(&'a AtomicUsize);

impl<'a> InFlight<'a> {
    pub(super) fn new(counter: &'a AtomicUsize) -> Self {
        counter.fetch_add(1, Ordering::SeqCst);
        Self(counter)
    }
}

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
