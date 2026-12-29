use mrv_mailbox::MailboxEvents;

use super::*;
use mrv_types::AccountStatus;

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
    MailboxEvents::folder_counts_changed(&bus, &[FolderId(2)]);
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
fn sync_reports_become_core_events() {
    let bus = EventBus::new(8);
    let mut events = bus.subscribe();
    SyncEvents::folder_tree_changed(&bus, AccountId(2));
    MailboxEvents::folder_counts_changed(&bus, &[FolderId(7)]);
    let tree = CoreEvent::FolderTreeChanged {
        account: AccountId(2),
    };
    let counts = CoreEvent::FolderCountsChanged {
        folder_ids: vec![FolderId(7)],
    };
    assert_eq!(events.try_recv().unwrap(), tree);
    assert_eq!(events.try_recv().unwrap(), counts);
    bus.account_status_changed(AccountId(2), AccountStatus::Offline, Some("refused"));
    let status = CoreEvent::AccountStatusChanged {
        account: AccountId(2),
        status: AccountStatus::Offline,
        error: Some("refused".into()),
    };
    assert_eq!(events.try_recv().unwrap(), status);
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

#[test]
fn account_reports_become_core_events() {
    let bus = EventBus::new(8);
    let mut events = bus.subscribe();
    bus.accounts_changed();
    assert_eq!(events.try_recv().unwrap(), CoreEvent::AccountsChanged);
}

#[test]
fn setup_progress_becomes_a_core_event() {
    let bus = EventBus::new(8);
    let mut events = bus.subscribe();
    bus.setup_progress(SetupId(1), SetupStage::LookingUp);
    let progress = CoreEvent::AccountSetupProgress {
        setup_id: SetupId(1),
        stage: SetupStage::LookingUp,
    };
    assert_eq!(events.try_recv().unwrap(), progress);
}
