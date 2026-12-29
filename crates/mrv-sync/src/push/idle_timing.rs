//! The two waits of the IDLE loop.
use std::time::Duration;

// ANCHOR: idle_timing
/// How long the IDLE loop waits, shorter in tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleTiming {
    /// Quiet time after a sync before IDLE starts, so a burst of work
    /// doesn't enter and leave IDLE each time (`kIdleWaitSeconds`, 2 s).
    pub settle: Duration,
    /// The longest one IDLE lasts: servers may drop a client idle for 30
    /// minutes (RFC 2177 §3), so `DONE` and a new `IDLE` come after 29.
    pub refresh: Duration,
}
// ANCHOR_END: idle_timing

impl Default for IdleTiming {
    fn default() -> Self {
        Self {
            settle: Duration::from_secs(2),
            refresh: Duration::from_mins(29),
        }
    }
}

#[cfg(test)]
#[path = "idle_timing_tests.rs"]
mod tests;
