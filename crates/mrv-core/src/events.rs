use mrv_types::{FolderId, ViewHandle};
use serde::Serialize;
use tokio::sync::broadcast;

/// Everything the core announces. Each phase adds the variants it names in
/// 02-architecture; the desktop app forwards them to the webview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "type")]
pub enum CoreEvent {
    Started,
    /// A setting was written. `scope` is its stored text: `app` or `account:<id>`.
    SettingChanged {
        scope: String,
        key: String,
    },
    /// Rows changed in these open views. Live views emit it from Phase 4.6;
    /// until then only tests and the demo transport send it.
    MessagesChanged {
        view_ids: Vec<ViewHandle>,
    },
    /// Total or unread counts changed for these folders. Emitted from
    /// Phase 4.6, like `MessagesChanged`.
    FolderCountsChanged {
        folder_ids: Vec<FolderId>,
    },
}

/// Fan-out of [`CoreEvent`]s to any number of listeners. A listener that
/// falls more than `capacity` events behind skips ahead and is told so.
#[derive(Debug, Clone)]
pub struct EventBus {
    sender: broadcast::Sender<CoreEvent>,
}

impl EventBus {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    /// Sends to every current listener. With no listeners the event is
    /// dropped, which is fine: events announce changes, the database holds state.
    pub fn emit(&self, event: CoreEvent) {
        let _ = self.sender.send(event);
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.sender.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscribers_receive_emitted_events() {
        let bus = EventBus::new(8);
        let mut first = bus.subscribe();
        let mut second = bus.subscribe();
        bus.emit(CoreEvent::Started);
        assert_eq!(first.try_recv().unwrap(), CoreEvent::Started);
        assert_eq!(second.try_recv().unwrap(), CoreEvent::Started);
    }

    #[test]
    fn emitting_without_subscribers_is_harmless() {
        EventBus::new(8).emit(CoreEvent::Started);
    }

    #[test]
    fn events_serialize_with_a_type_tag() {
        let json = serde_json::to_string(&CoreEvent::Started).unwrap();
        assert_eq!(json, r#"{"type":"Started"}"#);
    }
}
