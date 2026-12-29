//! Whether the computer is online (10.3.3, decision 0030): `NetworkManager`
//! over D-Bus, or "always online" where there is none. The sync engine
//! makes no attempts while offline and reconnects as soon as it is back.
mod always_online;
mod nm_monitor;
mod sleep_watch;

use std::sync::Arc;

use tokio::sync::watch;

pub use always_online::AlwaysOnline;
pub use nm_monitor::{NmMonitor, nm_state_is_online};
pub use sleep_watch::{
    LogindSleep, NoSleepSignals, Sleep, SleepSignals, sleep_event, system_sleep_signals,
};

// ANCHOR: connectivity
/// The network as the sync engine needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connectivity {
    Online,
    Offline,
}

/// Something that knows whether the computer is online and says so when
/// it changes.
pub trait ConnectivityMonitor: Send + Sync {
    /// The current state; `changed()` on it wakes at every change.
    fn subscribe(&self) -> watch::Receiver<Connectivity>;
}
// ANCHOR_END: connectivity

/// `NetworkManager` when the system bus has it, otherwise [`AlwaysOnline`].
pub async fn system_connectivity() -> Arc<dyn ConnectivityMonitor> {
    match NmMonitor::start().await {
        Ok(monitor) => Arc::new(monitor),
        Err(error) => {
            tracing::info!(%error, "no NetworkManager on the system bus; assuming online");
            Arc::new(AlwaysOnline::new())
        }
    }
}
