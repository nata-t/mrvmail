//! `NetworkManager`'s `State` over the system bus, followed through its
//! `StateChanged` signal (decision 0030).
use futures_util::StreamExt;
use tokio::sync::watch;
use zbus::{Connection, Proxy};

use super::{Connectivity, ConnectivityMonitor};

const SERVICE: &str = "org.freedesktop.NetworkManager";
const PATH: &str = "/org/freedesktop/NetworkManager";

/// `NM_STATE_CONNECTED_LOCAL`: connected to a network, without a route to
/// the internet. A mail server on the LAN still works, so this counts.
const CONNECTED_LOCAL: u32 = 50;

// ANCHOR: nm_state_is_online
/// Whether an `NMState` value means mail can be fetched.
#[must_use]
pub fn nm_state_is_online(state: u32) -> bool {
    state >= CONNECTED_LOCAL
}
// ANCHOR_END: nm_state_is_online

/// Follows `NetworkManager` until it is dropped.
pub struct NmMonitor {
    state: watch::Sender<Connectivity>,
    task: tokio::task::JoinHandle<()>,
}

impl NmMonitor {
    // ANCHOR: nm_start
    /// Reads the state now and follows it from then on.
    ///
    /// # Errors
    ///
    /// When there is no system bus or `NetworkManager` doesn't answer.
    pub async fn start() -> zbus::Result<Self> {
        let conn = Connection::system().await?;
        let proxy = Proxy::new(&conn, SERVICE, PATH, SERVICE).await?;
        let now: u32 = proxy.get_property("State").await?;
        let state = watch::Sender::new(from_nm(now));
        let mut changes = proxy.receive_signal("StateChanged").await?;
        let sender = state.clone();
        let task = tokio::spawn(async move {
            while let Some(message) = changes.next().await {
                if let Ok(value) = message.body().deserialize::<u32>() {
                    sender.send_if_modified(|current| replace(current, from_nm(value)));
                }
            }
        });
        Ok(Self { state, task })
    }
    // ANCHOR_END: nm_start
}

impl ConnectivityMonitor for NmMonitor {
    fn subscribe(&self) -> watch::Receiver<Connectivity> {
        self.state.subscribe()
    }
}

impl Drop for NmMonitor {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn from_nm(state: u32) -> Connectivity {
    if nm_state_is_online(state) {
        Connectivity::Online
    } else {
        Connectivity::Offline
    }
}

/// Sets `current` to `next`; `true` when that was a change.
fn replace(current: &mut Connectivity, next: Connectivity) -> bool {
    let changed = *current != next;
    *current = next;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_and_global_connections_count_as_online() {
        // NM_STATE_*: UNKNOWN 0, ASLEEP 10, DISCONNECTED 20, DISCONNECTING 30,
        // CONNECTING 40, CONNECTED_LOCAL 50, CONNECTED_SITE 60, GLOBAL 70.
        let online: Vec<u32> = [0, 10, 20, 30, 40, 50, 60, 70]
            .into_iter()
            .filter(|s| nm_state_is_online(*s))
            .collect();
        assert_eq!(online, [50, 60, 70]);
    }

    #[test]
    fn only_a_real_change_notifies() {
        let mut current = Connectivity::Online;
        assert!(!replace(&mut current, Connectivity::Online));
        assert!(replace(&mut current, Connectivity::Offline));
        assert_eq!(current, Connectivity::Offline);
    }
}
