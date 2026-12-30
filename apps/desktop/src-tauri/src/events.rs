use mrv_core::CoreEvent;
use mrv_types::{
    AccountId, AccountStatus, ConnectionState, FolderId, JobId, MessageId, SetupId, SetupStage,
    SyncProgress, ViewHandle,
};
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
    /// The account's status dot: connecting, online, offline or needs sign-in.
    AccountStatusChanged {
        account: AccountId,
        status: AccountStatus,
        error: Option<String>,
    },
    /// The computer went online or offline (10.3.3).
    ConnectivityChanged {
        online: bool,
    },
    /// How the account is kept current: "Live", "Checking every 10 min",
    /// "Reconnecting in 32 s" (Phase 10).
    AccountConnection {
        account: AccountId,
        state: ConnectionState,
    },
    /// A folder sync moved on: the status footer shows "Syncing Inbox — n of m".
    SyncProgress {
        progress: SyncProgress,
    },
    /// A message's body arrived: the reader loads it.
    MessageBodyReady {
        id: MessageId,
    },
}

impl CoreEventPayload {
    /// The webview's copy of `event`, or `None` for events that stay inside
    /// the core. `MessagesIngested` can name 100,000 messages after an
    /// import, and the UI never receives big lists; it hears the
    /// `FolderCountsChanged` that follows instead.
    #[must_use]
    pub fn from_core(event: CoreEvent) -> Option<Self> {
        match event {
            CoreEvent::MessagesIngested { .. }
            | CoreEvent::MessagesRemoved { .. }
            | CoreEvent::AccountSynced { .. }
            | CoreEvent::NewMail { .. }
            | CoreEvent::UnreadTotalChanged { .. } => None,
            CoreEvent::JobProgress {
                job_id,
                kind,
                done,
                total,
            } => Some(Self::JobProgress {
                job_id,
                job_kind: kind,
                done,
                total,
            }),
            CoreEvent::JobFinished {
                job_id,
                kind,
                ok,
                error,
            } => Some(Self::JobFinished {
                job_id,
                job_kind: kind,
                ok,
                error,
            }),
            other => Self::mirror(other),
        }
    }

    /// The variants that carry the same fields on both sides.
    fn mirror(event: CoreEvent) -> Option<Self> {
        Some(match event {
            CoreEvent::Started => Self::Started,
            CoreEvent::SettingChanged { scope, key } => Self::SettingChanged { scope, key },
            CoreEvent::MessagesChanged { view_ids } => Self::MessagesChanged { view_ids },
            CoreEvent::FolderCountsChanged { folder_ids } => {
                Self::FolderCountsChanged { folder_ids }
            }
            CoreEvent::FolderTreeChanged { account } => Self::FolderTreeChanged { account },
            CoreEvent::RemoteContentChanged { message_ids } => {
                Self::RemoteContentChanged { message_ids }
            }
            CoreEvent::AccountsChanged => Self::AccountsChanged,
            CoreEvent::AccountSetupProgress { setup_id, stage } => {
                Self::AccountSetupProgress { setup_id, stage }
            }
            CoreEvent::AccountNeedsAuth { account } => Self::AccountNeedsAuth { account },
            CoreEvent::SyncProgress { progress } => Self::SyncProgress { progress },
            CoreEvent::ConnectivityChanged { online } => Self::ConnectivityChanged { online },
            CoreEvent::AccountConnection { account, state } => {
                Self::AccountConnection { account, state }
            }
            CoreEvent::MessageBodyReady { id } => Self::MessageBodyReady { id },
            CoreEvent::AccountStatusChanged {
                account,
                status,
                error,
            } => Self::AccountStatusChanged {
                account,
                status,
                error,
            },
            // Handled by `from_core` before it gets here.
            CoreEvent::MessagesIngested { .. }
            | CoreEvent::MessagesRemoved { .. }
            | CoreEvent::AccountSynced { .. }
            | CoreEvent::NewMail { .. }
            | CoreEvent::UnreadTotalChanged { .. }
            | CoreEvent::JobProgress { .. }
            | CoreEvent::JobFinished { .. } => return None,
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
#[path = "events_tests.rs"]
mod tests;
