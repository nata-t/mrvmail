//! Waking from sleep (10.3.4): every supervisor hears `Resumed`, drops its
//! connections, which may have died silently, and polls everything.
use std::sync::{Arc, PoisonError};

use mrv_net::{Sleep, SleepSignals};
use mrv_sync::SyncCommand;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use crate::SyncService;

/// The sleep source and the task that follows it.
pub(crate) struct SleepWatch {
    _signals: Arc<dyn SleepSignals>,
    forwarder: JoinHandle<()>,
}

impl Drop for SleepWatch {
    fn drop(&mut self) {
        self.forwarder.abort();
    }
}

// ANCHOR: forward_wakes
/// Calls `on_wake` after every resume `signals` reports.
pub fn forward_wakes(
    signals: &Arc<dyn SleepSignals>,
    on_wake: impl Fn() + Send + 'static,
) -> JoinHandle<()> {
    let mut events = signals.subscribe();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(Sleep::Resumed) | Err(RecvError::Lagged(_)) => on_wake(),
                Ok(Sleep::Suspending) => {}
                Err(RecvError::Closed) => return,
            }
        }
    })
}
// ANCHOR_END: forward_wakes

impl SyncService {
    /// Follows `signals` from now on. The app calls this once at launch.
    pub fn watch_sleep(self: &Arc<Self>, signals: Arc<dyn SleepSignals>) {
        let service = Arc::downgrade(self);
        let forwarder = forward_wakes(&signals, move || {
            if let Some(service) = service.upgrade() {
                service.resume_all();
            }
        });
        let watch = SleepWatch {
            _signals: signals,
            forwarder,
        };
        *self.sleep.lock().unwrap_or_else(PoisonError::into_inner) = Some(watch);
    }

    /// Tells every supervisor the computer woke up.
    pub fn resume_all(&self) {
        for handle in self.lock().values() {
            let _ = handle.requester().request(SyncCommand::Resumed);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use mrv_net::testing::ScriptedSleep;

    use super::*;

    #[tokio::test]
    async fn only_a_resume_calls_back() {
        let scripted = Arc::new(ScriptedSleep::new());
        let signals: Arc<dyn SleepSignals> = scripted.clone();
        let wakes = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&wakes);
        let task = forward_wakes(&signals, move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        scripted.send(Sleep::Suspending);
        scripted.send(Sleep::Resumed);
        let done = async {
            while wakes.load(Ordering::SeqCst) == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(1), done)
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        task.abort();
    }
}
