//! A connectivity monitor a test flips by hand.
use tokio::sync::watch;

use crate::connectivity::{Connectivity, ConnectivityMonitor};

/// Starts online; [`ScriptedConnectivity::set`] changes it.
pub struct ScriptedConnectivity {
    state: watch::Sender<Connectivity>,
}

impl ScriptedConnectivity {
    #[must_use]
    pub fn new(start: Connectivity) -> Self {
        Self {
            state: watch::Sender::new(start),
        }
    }

    pub fn set(&self, next: Connectivity) {
        self.state.send_replace(next);
    }
}

impl ConnectivityMonitor for ScriptedConnectivity {
    fn subscribe(&self) -> watch::Receiver<Connectivity> {
        self.state.subscribe()
    }
}
