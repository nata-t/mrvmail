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
