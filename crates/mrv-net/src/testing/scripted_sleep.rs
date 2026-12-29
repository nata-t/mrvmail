//! A sleep signal source a test drives by hand.
use tokio::sync::broadcast;

use crate::connectivity::{Sleep, SleepSignals};

pub struct ScriptedSleep {
    sender: broadcast::Sender<Sleep>,
}

impl ScriptedSleep {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sender: broadcast::channel(8).0,
        }
    }

    /// Sends `event` to every subscriber.
    pub fn send(&self, event: Sleep) {
        let _ = self.sender.send(event);
    }
}

impl Default for ScriptedSleep {
    fn default() -> Self {
        Self::new()
    }
}

impl SleepSignals for ScriptedSleep {
    fn subscribe(&self) -> broadcast::Receiver<Sleep> {
        self.sender.subscribe()
    }
}
