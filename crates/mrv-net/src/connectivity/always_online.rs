//! The monitor for systems without `NetworkManager`: always online, so the
//! sync engine behaves as before Phase 10, retrying with backoff.
use tokio::sync::watch;

use super::{Connectivity, ConnectivityMonitor};

pub struct AlwaysOnline {
    state: watch::Sender<Connectivity>,
}

impl AlwaysOnline {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: watch::Sender::new(Connectivity::Online),
        }
    }
}

impl Default for AlwaysOnline {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectivityMonitor for AlwaysOnline {
    fn subscribe(&self) -> watch::Receiver<Connectivity> {
        self.state.subscribe()
    }
}
