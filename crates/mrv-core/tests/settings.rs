//! Settings through the core: key checks, the size limit and the change event.
#![allow(clippy::unwrap_used)]

use mrv_core::{Core, CoreError, CoreEvent, MAX_SETTING_BYTES, SettingKey, SettingScope};
use mrv_testkit::TempDataDir;
use mrv_types::AccountId;
use serde_json::json;

fn key(raw: &str) -> SettingKey {
    SettingKey::parse(raw).unwrap()
}

#[tokio::test]
async fn set_then_get_returns_the_value() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let value = json!({ "theme": "dark", "density": "compact", "fontScale": 1.0 });
    core.settings()
        .set(&SettingScope::App, &key("ui.theme"), &value)
        .await
        .unwrap();
    let read = core
        .settings()
        .get(&SettingScope::App, &key("ui.theme"))
        .await
        .unwrap();
    assert_eq!(read, Some(value));
}

#[tokio::test]
async fn a_missing_setting_is_none() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let scope = SettingScope::Account(AccountId(1));
    assert_eq!(
        core.settings().get(&scope, &key("ui.tabs")).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn settings_survive_a_restart() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    core.settings()
        .set(&SettingScope::App, &key("ui.panes"), &json!([30, 70]))
        .await
        .unwrap();
    core.shutdown().unwrap();

    let again = Core::open(dir.config()).unwrap();
    let read = again
        .settings()
        .get(&SettingScope::App, &key("ui.panes"))
        .await
        .unwrap();
    assert_eq!(read, Some(json!([30, 70])));
}

#[test]
fn an_invalid_key_is_rejected() {
    let error = SettingKey::parse("UI/tabs").unwrap_err();
    assert!(matches!(error, CoreError::InvalidSettingKey(raw) if raw == "UI/tabs"));
}

#[tokio::test]
async fn an_oversize_value_is_rejected_and_not_stored() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let big = json!("x".repeat(MAX_SETTING_BYTES));
    let error = core
        .settings()
        .set(&SettingScope::App, &key("ui.tabs"), &big)
        .await
        .unwrap_err();
    assert!(matches!(error, CoreError::SettingTooLarge { bytes, .. } if bytes > MAX_SETTING_BYTES));
    assert_eq!(
        core.settings()
            .get(&SettingScope::App, &key("ui.tabs"))
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn set_emits_setting_changed() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mut events = core.events().subscribe();
    let scope = SettingScope::Account(AccountId(9));
    core.settings()
        .set(&scope, &key("ui.sidebar"), &json!({}))
        .await
        .unwrap();
    let expected = CoreEvent::SettingChanged {
        scope: "account:9".into(),
        key: "ui.sidebar".into(),
    };
    assert_eq!(events.try_recv().unwrap(), expected);
}
