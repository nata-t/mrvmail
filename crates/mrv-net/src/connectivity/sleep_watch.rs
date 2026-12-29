//! Suspend and resume from logind (10.3.4): `PrepareForSleep(true)` before
//! the computer sleeps, `PrepareForSleep(false)` after it wakes. IDLE
//! sockets die silently during sleep, so a wake means "reconnect now".
use futures_util::StreamExt;
use tokio::sync::broadcast;
use zbus::{Connection, Proxy};

const SERVICE: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

/// One step of a suspend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sleep {
    Suspending,
    Resumed,
}

/// Something that says when the computer sleeps and wakes.
pub trait SleepSignals: Send + Sync {
    fn subscribe(&self) -> broadcast::Receiver<Sleep>;
}

// ANCHOR: sleep_event
/// What a `PrepareForSleep` argument means.
#[must_use]
pub fn sleep_event(start: bool) -> Sleep {
    if start {
        Sleep::Suspending
    } else {
        Sleep::Resumed
    }
}
// ANCHOR_END: sleep_event

/// logind's `PrepareForSleep`, followed until dropped.
pub struct LogindSleep {
    sender: broadcast::Sender<Sleep>,
    task: tokio::task::JoinHandle<()>,
}

impl LogindSleep {
    /// Follows logind on the system bus.
    ///
    /// # Errors
    ///
    /// When there is no system bus or no logind.
    pub async fn start() -> zbus::Result<Self> {
        let conn = Connection::system().await?;
        let proxy = Proxy::new(&conn, SERVICE, PATH, MANAGER).await?;
        let mut signals = proxy.receive_signal("PrepareForSleep").await?;
        let (sender, _) = broadcast::channel(8);
        let out = sender.clone();
        let task = tokio::spawn(async move {
            while let Some(message) = signals.next().await {
                if let Ok(start) = message.body().deserialize::<bool>() {
                    let _ = out.send(sleep_event(start));
                }
            }
        });
        Ok(Self { sender, task })
    }
}

impl SleepSignals for LogindSleep {
    fn subscribe(&self) -> broadcast::Receiver<Sleep> {
        self.sender.subscribe()
    }
}

impl Drop for LogindSleep {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Where there is no logind: no sleep is ever reported, and TCP keepalive
/// still finds the dead sockets.
pub struct NoSleepSignals {
    sender: broadcast::Sender<Sleep>,
}

impl NoSleepSignals {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sender: broadcast::channel(1).0,
        }
    }
}

impl Default for NoSleepSignals {
    fn default() -> Self {
        Self::new()
    }
}

impl SleepSignals for NoSleepSignals {
    fn subscribe(&self) -> broadcast::Receiver<Sleep> {
        self.sender.subscribe()
    }
}

/// logind when the system bus has it, otherwise [`NoSleepSignals`].
pub async fn system_sleep_signals() -> std::sync::Arc<dyn SleepSignals> {
    match LogindSleep::start().await {
        Ok(watch) => std::sync::Arc::new(watch),
        Err(error) => {
            tracing::info!(%error, "no logind on the system bus; not following suspend");
            std::sync::Arc::new(NoSleepSignals::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepare_for_sleep_true_is_suspending_and_false_is_resumed() {
        assert_eq!(sleep_event(true), Sleep::Suspending);
        assert_eq!(sleep_event(false), Sleep::Resumed);
    }
}
