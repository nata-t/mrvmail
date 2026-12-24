use mrv_core::CoreEvent;
use mrv_types::{AccountId, FolderId, JobId, MessageId, SetupId, SetupStage, ViewHandle};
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
    SettingChanged {
        scope: String,
        key: String,
    },
    MessagesChanged {
        view_ids: Vec<ViewHandle>,
    },
    FolderCountsChanged {
        folder_ids: Vec<FolderId>,
    },
    /// The account's folders changed: refetch its tree.
    FolderTreeChanged {
        account: AccountId,
    },
    /// `job_kind` is the core's `kind`: here `kind` already names the event.
    JobProgress {
        job_id: JobId,
        job_kind: String,
        done: u64,
        total: u64,
    },
    JobFinished {
        job_id: JobId,
        job_kind: String,
        ok: bool,
        error: Option<String>,
    },
    /// Empty `message_ids` means every open body.
    RemoteContentChanged {
        message_ids: Vec<MessageId>,
    },
    AccountsChanged,
    AccountSetupProgress {
        setup_id: SetupId,
        stage: SetupStage,
    },
    /// The account's sign-in stopped working: badge it and offer "Sign in again".
    AccountNeedsAuth {
        account: AccountId,
    },
}

impl CoreEventPayload {
    /// The webview's copy of `event`, or `None` for events that stay inside
    /// the core. `MessagesIngested` can name 100,000 messages after an
    /// import, and the UI never receives big lists; it hears the
    /// `FolderCountsChanged` that follows instead.
    #[must_use]
    pub fn from_core(event: CoreEvent) -> Option<Self> {
        Some(match event {
            CoreEvent::Started => Self::Started,
            CoreEvent::SettingChanged { scope, key } => Self::SettingChanged { scope, key },
            CoreEvent::MessagesChanged { view_ids } => Self::MessagesChanged { view_ids },
            CoreEvent::FolderCountsChanged { folder_ids } => {
                Self::FolderCountsChanged { folder_ids }
            }
            CoreEvent::FolderTreeChanged { account } => Self::FolderTreeChanged { account },
            CoreEvent::JobProgress {
                job_id,
                kind,
                done,
                total,
            } => Self::JobProgress {
                job_id,
                job_kind: kind,
                done,
                total,
            },
            CoreEvent::JobFinished {
                job_id,
                kind,
                ok,
                error,
            } => Self::JobFinished {
                job_id,
                job_kind: kind,
                ok,
                error,
            },
            CoreEvent::RemoteContentChanged { message_ids } => {
                Self::RemoteContentChanged { message_ids }
            }
            CoreEvent::AccountsChanged => Self::AccountsChanged,
            CoreEvent::AccountSetupProgress { setup_id, stage } => {
                Self::AccountSetupProgress { setup_id, stage }
            }
            CoreEvent::AccountNeedsAuth { account } => Self::AccountNeedsAuth { account },
            CoreEvent::MessagesIngested { .. } => return None,
        })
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
    let Some(payload) = CoreEventPayload::from_core(event) else {
        return;
    };
    if let Err(error) = payload.emit(app) {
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
        let json = serde_json::to_value(CoreEventPayload::from_core(event).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "SettingChanged", "scope": "app", "key": "ui.tabs" })
        );
        let started =
            serde_json::to_value(CoreEventPayload::from_core(CoreEvent::Started).unwrap()).unwrap();
        assert_eq!(started, serde_json::json!({ "kind": "Started" }));
        let changed = CoreEvent::MessagesChanged {
            view_ids: vec![ViewHandle(2)],
        };
        let json = serde_json::to_value(CoreEventPayload::from_core(changed).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "MessagesChanged", "view_ids": [2] })
        );
    }

    #[test]
    fn job_events_reach_the_webview_with_job_kind() {
        let progress = CoreEvent::JobProgress {
            job_id: mrv_types::JobId(4),
            kind: "import_mailbox".into(),
            done: 10,
            total: 20,
        };
        let json = serde_json::to_value(CoreEventPayload::from_core(progress).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "JobProgress", "job_id": 4, "job_kind": "import_mailbox", "done": 10, "total": 20 })
        );
    }

    #[test]
    fn setup_progress_reaches_the_webview() {
        let progress = CoreEvent::AccountSetupProgress {
            setup_id: mrv_types::SetupId(2),
            stage: SetupStage::Guessing {
                host: "mail.example.com".into(),
                port: 993,
            },
        };
        let json = serde_json::to_value(CoreEventPayload::from_core(progress).unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "kind": "AccountSetupProgress",
                "setup_id": 2,
                "stage": { "kind": "guessing", "host": "mail.example.com", "port": 993 }
            })
        );
    }

    #[test]
    fn ingested_ids_stay_in_the_core() {
        let ingested = CoreEvent::MessagesIngested {
            ids: vec![mrv_types::MessageId(1)],
        };
        assert_eq!(CoreEventPayload::from_core(ingested), None);
    }
}
