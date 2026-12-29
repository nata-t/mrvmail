//! The network state as the rest of the app sees it (10.3.3): each change
//! from the monitor becomes `CoreEvent::ConnectivityChanged`.
use std::sync::Arc;

use mrv_net::{Connectivity, ConnectivityMonitor};
use tokio::task::JoinHandle;

use crate::{CoreEvent, EventBus, SyncService};

/// The monitor and the task that turns its changes into events.
pub(crate) struct ConnectivityWatch {
    pub(crate) monitor: Arc<dyn ConnectivityMonitor>,
    forwarder: JoinHandle<()>,
}

impl Drop for ConnectivityWatch {
    fn drop(&mut self) {
        self.forwarder.abort();
    }
}

impl SyncService {
    /// Follows `monitor` from now on: its changes become
    /// `ConnectivityChanged` events. The app calls this once at launch.
    pub fn watch_connectivity(&self, monitor: Arc<dyn ConnectivityMonitor>) {
        let forwarder = forward_connectivity(&monitor, self.events.clone());
        let watch = ConnectivityWatch { monitor, forwarder };
        *self
            .connectivity
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(watch);
    }

    /// What each new supervisor follows (10.3.5); `None` before a monitor
    /// is set, which counts as always online.
    pub(crate) fn connectivity_receiver(
        &self,
    ) -> Option<tokio::sync::watch::Receiver<Connectivity>> {
        let watch = self
            .connectivity
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        watch.as_ref().map(|w| w.monitor.subscribe())
    }

    /// Whether the computer is online now; `true` before a monitor is set.
    #[must_use]
    pub fn online(&self) -> bool {
        let watch = self
            .connectivity
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        watch
            .as_ref()
            .is_none_or(|w| *w.monitor.subscribe().borrow() == Connectivity::Online)
    }
}

// ANCHOR: forward_connectivity
/// Emits `ConnectivityChanged` for every change `monitor` reports, until
/// the task is aborted or the monitor goes away.
pub fn forward_connectivity(
    monitor: &Arc<dyn ConnectivityMonitor>,
    events: EventBus,
) -> JoinHandle<()> {
    let mut state = monitor.subscribe();
    tokio::spawn(async move {
        while state.changed().await.is_ok() {
            let online = *state.borrow_and_update() == Connectivity::Online;
            events.emit(CoreEvent::ConnectivityChanged { online });
        }
    })
}
// ANCHOR_END: forward_connectivity

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use mrv_net::testing::ScriptedConnectivity;

    use super::*;

    #[tokio::test]
    async fn every_change_becomes_an_event() {
        let scripted = Arc::new(ScriptedConnectivity::new(Connectivity::Online));
        let monitor: Arc<dyn ConnectivityMonitor> = scripted.clone();
        let events = EventBus::new(8);
        let mut heard = events.subscribe();
        let task = forward_connectivity(&monitor, events);
        for (next, online) in [(Connectivity::Offline, false), (Connectivity::Online, true)] {
            scripted.set(next);
            let event = tokio::time::timeout(Duration::from_secs(1), heard.recv()).await;
            assert_eq!(
                event.unwrap().unwrap(),
                CoreEvent::ConnectivityChanged { online }
            );
        }
        task.abort();
    }
}
