//! Whether a person is using the app. The UI reports it
//! (`sync_set_user_idle`); the prefetch job waits for `kIdleTimeInSec` of
//! quiet before it downloads (`nsAutoSyncManager`'s `mail:appIdle`).
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Thunderbird's `kIdleTimeInSec`.
pub const IDLE_AFTER: Duration = Duration::from_secs(10);

/// The last word from the UI about the user.
#[derive(Debug)]
pub struct UserActivity {
    idle_since: Mutex<Option<Instant>>,
}

impl Default for UserActivity {
    /// Idle until the UI says otherwise, so a headless core prefetches.
    fn default() -> Self {
        Self {
            idle_since: Mutex::new(
                Instant::now()
                    .checked_sub(IDLE_AFTER)
                    .or_else(|| Some(Instant::now())),
            ),
        }
    }
}

impl UserActivity {
    /// The UI's report: `true` when nothing happened for a while, `false`
    /// on the first click or key after that.
    pub fn set_idle(&self, idle: bool) {
        let mut since = self
            .idle_since
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *since = idle.then(|| since.unwrap_or_else(Instant::now));
    }

    /// How long the user has been idle; `None` while active.
    #[must_use]
    pub fn idle_for(&self) -> Option<Duration> {
        self.idle_since
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .map(|since| since.elapsed())
    }
}
