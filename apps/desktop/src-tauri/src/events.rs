use mrv_core::CoreEvent;
use mrv_types::{FolderId, ViewHandle};
use serde::Serialize;
use tauri::AppHandle;
use tauri_specta::Event;
use tokio::sync::broadcast::{Receiver, error::RecvError};

// ANCHOR: core_event_payload
/// [`CoreEvent`] as the webview receives it. It mirrors the core's enum so
/// that mrv-core needs no Tauri types; `kind` names the variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, Event)]
#[serde(tag = "kind")]
pub enum CoreEventPayload {
    Started,
    SettingChanged { scope: String, key: String },
    MessagesChanged { view_ids: Vec<ViewHandle> },
    FolderCountsChanged { folder_ids: Vec<FolderId> },
}

impl From<CoreEvent> for CoreEventPayload {
    fn from(event: CoreEvent) -> Self {
        match event {
            CoreEvent::Started => Self::Started,
            CoreEvent::SettingChanged { scope, key } => Self::SettingChanged { scope, key },
            CoreEvent::MessagesChanged { view_ids } => Self::MessagesChanged { view_ids },
            CoreEvent::FolderCountsChanged { folder_ids } => {
                Self::FolderCountsChanged { folder_ids }
            }
        }
    }
}
// ANCHOR_END: core_event_payload

// ANCHOR: forward_core_events
/// Sends every core event to the webview until the core's bus closes.
pub fn forward_core_events(app: AppHandle, mut events: Receiver<CoreEvent>) {
    tauri::async_runtime::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => emit(&app, event),
                // Events only say what to refetch; the database still holds
                // the truth. Later phases add a full refresh for this case.
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "webview missed core events");
                }
                Err(RecvError::Closed) => break,
            }
        }
    });
}
// ANCHOR_END: forward_core_events

fn emit(app: &AppHandle, event: CoreEvent) {
    if let Err(error) = CoreEventPayload::from(event).emit(app) {
        tracing::warn!(%error, "could not send a core event to the webview");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payloads_mirror_core_events_with_a_kind_tag() {
        let event = CoreEvent::SettingChanged {
            scope: "app".into(),
            key: "ui.tabs".into(),
        };
        let json = serde_json::to_value(CoreEventPayload::from(event)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "SettingChanged", "scope": "app", "key": "ui.tabs" })
        );
        let started = serde_json::to_value(CoreEventPayload::from(CoreEvent::Started)).unwrap();
        assert_eq!(started, serde_json::json!({ "kind": "Started" }));
        let changed = CoreEvent::MessagesChanged {
            view_ids: vec![ViewHandle(2)],
        };
        let json = serde_json::to_value(CoreEventPayload::from(changed)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "MessagesChanged", "view_ids": [2] })
        );
    }
}
