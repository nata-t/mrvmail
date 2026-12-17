use mrv_jobs::{JobEvents, JobRef};
use mrv_mailbox::MailboxEvents;
use mrv_types::{FolderId, JobId, MessageId, ViewHandle};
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
    /// Rows changed in these open views: new mail matched their filters and
    /// they were rebuilt. The UI refetches their windows.
    MessagesChanged {
        view_ids: Vec<ViewHandle>,
    },
    /// New messages were committed, from any ingest path (import now; sync,
    /// POP3 and Exchange later). The indexing pipeline starts here.
    MessagesIngested {
        ids: Vec<MessageId>,
    },
    /// A running job's progress, at most ten times a second. `done` and
    /// `total` are in the job's own units (bytes for an import).
    JobProgress {
        job_id: JobId,
        kind: String,
        done: u64,
        total: u64,
    },
    /// A job ended: done (`ok`), failed or cancelled (`error` says which).
    JobFinished {
        job_id: JobId,
        kind: String,
        ok: bool,
        error: Option<String>,
    },
    /// Total or unread counts changed for these folders.
    FolderCountsChanged {
        folder_ids: Vec<FolderId>,
    },
    /// What these messages may load from the network changed: their open
    /// bodies reload. Empty means every message (a sender or domain rule).
    RemoteContentChanged {
        message_ids: Vec<MessageId>,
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

// ANCHOR: mailbox_events_for_bus
/// The mailbox crate sits below the core, so it reports through this trait
/// and the bus turns each call into a [`CoreEvent`].
impl MailboxEvents for EventBus {
    fn messages_ingested(&self, ids: &[MessageId]) {
        self.emit(CoreEvent::MessagesIngested { ids: ids.to_vec() });
    }

    fn folder_counts_changed(&self, folder_ids: &[FolderId]) {
        self.emit(CoreEvent::FolderCountsChanged {
            folder_ids: folder_ids.to_vec(),
        });
    }

    fn views_changed(&self, views: &[ViewHandle]) {
        self.emit(CoreEvent::MessagesChanged {
            view_ids: views.to_vec(),
        });
    }
}
// ANCHOR_END: mailbox_events_for_bus

/// Jobs report through this trait, like the mailbox.
impl JobEvents for EventBus {
    fn job_progress(&self, job: JobRef<'_>, done: u64, total: u64) {
        self.emit(CoreEvent::JobProgress {
            job_id: job.id,
            kind: job.kind.to_owned(),
            done,
            total,
        });
    }

    fn job_finished(&self, job: JobRef<'_>, error: Option<&str>) {
        self.emit(CoreEvent::JobFinished {
            job_id: job.id,
            kind: job.kind.to_owned(),
            ok: error.is_none(),
            error: error.map(str::to_owned),
        });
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
    fn mailbox_reports_become_core_events() {
        let bus = EventBus::new(8);
        let mut events = bus.subscribe();
        bus.messages_ingested(&[MessageId(4), MessageId(5)]);
        bus.folder_counts_changed(&[FolderId(2)]);
        let ingested = CoreEvent::MessagesIngested {
            ids: vec![MessageId(4), MessageId(5)],
        };
        let counts = CoreEvent::FolderCountsChanged {
            folder_ids: vec![FolderId(2)],
        };
        assert_eq!(events.try_recv().unwrap(), ingested);
        assert_eq!(events.try_recv().unwrap(), counts);
    }

    #[test]
    fn job_reports_become_core_events() {
        let bus = EventBus::new(8);
        let mut events = bus.subscribe();
        let job = JobRef {
            id: JobId(3),
            kind: "import_mailbox",
        };
        bus.job_progress(job, 5, 10);
        bus.job_finished(job, Some("cancelled"));
        let progress = CoreEvent::JobProgress {
            job_id: JobId(3),
            kind: "import_mailbox".into(),
            done: 5,
            total: 10,
        };
        let finished = CoreEvent::JobFinished {
            job_id: JobId(3),
            kind: "import_mailbox".into(),
            ok: false,
            error: Some("cancelled".into()),
        };
        assert_eq!(events.try_recv().unwrap(), progress);
        assert_eq!(events.try_recv().unwrap(), finished);
    }

    #[test]
    fn events_serialize_with_a_type_tag() {
        let json = serde_json::to_string(&CoreEvent::Started).unwrap();
        assert_eq!(json, r#"{"type":"Started"}"#);
    }
}
