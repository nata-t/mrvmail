//! One sign-in at a time per issuer, and a pause between browser launches
//! (`gConnecting`, `gCooldown` and `COOLDOWN_MS` in `OAuth2.sys.mjs`).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::OAuthError;

/// Thunderbird's `COOLDOWN_MS`.
pub const COOLDOWN: Duration = Duration::from_secs(3);

#[derive(Debug, Default)]
struct Entry {
    active: bool,
    cooldown_until: Option<Instant>,
}

/// Shared by every flow of one app.
#[derive(Clone, Debug)]
pub(super) struct FlowGate {
    cooldown: Duration,
    entries: Arc<Mutex<HashMap<String, Entry>>>,
}

impl FlowGate {
    pub fn new(cooldown: Duration) -> Self {
        Self {
            cooldown,
            entries: Arc::default(),
        }
    }

    // ANCHOR: claim
    /// Claims `issuer` for one flow; dropping the guard releases it.
    pub fn claim(&self, issuer: &str) -> Result<GateGuard, OAuthError> {
        let mut entries = self.lock();
        let entry = entries.entry(issuer.to_owned()).or_default();
        if entry.active {
            return Err(OAuthError::AlreadyRunning);
        }
        let now = Instant::now();
        if let Some(remaining) = entry
            .cooldown_until
            .and_then(|until| until.checked_duration_since(now))
        {
            return Err(OAuthError::CoolingDown { remaining });
        }
        entry.active = true;
        Ok(GateGuard {
            gate: self.clone(),
            issuer: issuer.to_owned(),
        })
    }
    // ANCHOR_END: claim

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Holds an issuer while its flow runs.
#[derive(Debug)]
pub(super) struct GateGuard {
    gate: FlowGate,
    issuer: String,
}

impl GateGuard {
    /// The browser was just opened: start the cooldown.
    pub fn launched(&self) {
        let until = Instant::now() + self.gate.cooldown;
        if let Some(entry) = self.gate.lock().get_mut(&self.issuer) {
            entry.cooldown_until = Some(until);
        }
    }
}

impl Drop for GateGuard {
    fn drop(&mut self) {
        if let Some(entry) = self.gate.lock().get_mut(&self.issuer) {
            entry.active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_flow_per_issuer_until_the_guard_drops() {
        let gate = FlowGate::new(COOLDOWN);
        let guard = gate.claim("a").unwrap();
        assert!(matches!(gate.claim("a"), Err(OAuthError::AlreadyRunning)));
        assert!(gate.claim("b").is_ok());
        drop(guard);
        assert!(gate.claim("a").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn a_launch_starts_the_cooldown() {
        let gate = FlowGate::new(COOLDOWN);
        gate.claim("a").unwrap().launched();
        let Err(OAuthError::CoolingDown { remaining }) = gate.claim("a") else {
            panic!("expected a cooldown");
        };
        assert_eq!(remaining, COOLDOWN);
        tokio::time::advance(COOLDOWN).await;
        assert!(gate.claim("a").is_ok());
    }
}
