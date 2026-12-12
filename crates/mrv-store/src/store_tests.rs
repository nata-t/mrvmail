use super::*;
use crate::{SettingScope, get_setting, set_setting};

fn temp_store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("mrvmail.sqlite"), "0.1.0").unwrap();
    (dir, store)
}

#[test]
fn open_migrates_to_the_latest_version() {
    let (_dir, store) = temp_store();
    assert_eq!(store.schema_version().unwrap(), 2);
    assert_eq!(
        store.meta("core_version_at_create").unwrap().as_deref(),
        Some("0.1.0")
    );
}

#[test]
fn reopening_is_idempotent() {
    let (dir, store) = temp_store();
    let created = store.meta("created_at").unwrap();
    store.close().unwrap();

    let again = Store::open(&dir.path().join("mrvmail.sqlite"), "0.2.0").unwrap();
    assert_eq!(again.schema_version().unwrap(), 2);
    assert_eq!(again.meta("created_at").unwrap(), created);
    assert_eq!(
        again.meta("core_version_at_create").unwrap().as_deref(),
        Some("0.1.0")
    );
}

#[test]
fn reports_the_file_size() {
    let (_dir, store) = temp_store();
    assert!(store.file_size_bytes().unwrap() > 0);
}

#[test]
fn with_conn_reaches_the_settings_repository() {
    let (_dir, store) = temp_store();
    store
        .with_conn(|c| set_setting(c, &SettingScope::App, "ui.theme", "{}"))
        .unwrap();
    let value = store
        .with_conn(|c| get_setting(c, &SettingScope::App, "ui.theme"))
        .unwrap();
    assert_eq!(value.as_deref(), Some("{}"));
}
