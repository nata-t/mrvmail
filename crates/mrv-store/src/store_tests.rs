use super::*;
use crate::{SettingScope, get_setting, set_setting};

fn temp_store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("mrvmail.sqlite"), "0.1.0").unwrap();
    (dir, store)
}

#[tokio::test]
async fn open_migrates_to_the_latest_version() {
    let (_dir, store) = temp_store();
    assert_eq!(store.schema_version().await.unwrap(), 10);
    assert_eq!(
        store
            .meta("core_version_at_create")
            .await
            .unwrap()
            .as_deref(),
        Some("0.1.0")
    );
}

#[tokio::test]
async fn reopening_is_idempotent() {
    let (dir, store) = temp_store();
    let created = store.meta("created_at").await.unwrap();
    store.close().unwrap();

    let again = Store::open(&dir.path().join("mrvmail.sqlite"), "0.2.0").unwrap();
    assert_eq!(again.schema_version().await.unwrap(), 10);
    assert_eq!(again.meta("created_at").await.unwrap(), created);
    assert_eq!(
        again
            .meta("core_version_at_create")
            .await
            .unwrap()
            .as_deref(),
        Some("0.1.0")
    );
}

#[test]
fn reports_the_file_size() {
    let (_dir, store) = temp_store();
    assert!(store.file_size_bytes().unwrap() > 0);
}

#[tokio::test]
async fn the_writer_and_readers_reach_the_settings_repository() {
    let (_dir, store) = temp_store();
    store
        .writer()
        .write(|tx| set_setting(tx, &SettingScope::App, "ui.theme", "{}"))
        .await
        .unwrap();
    let value = store
        .readers()
        .read(|c| get_setting(c, &SettingScope::App, "ui.theme"))
        .await
        .unwrap();
    assert_eq!(value.as_deref(), Some("{}"));
}

#[tokio::test]
async fn readers_have_the_locale_collation_and_so_does_the_writer() {
    let (_dir, store) = temp_store();
    let sql = "SELECT 'a' < 'B' COLLATE locale";
    let writer: bool = store
        .writer()
        .write(move |tx| Ok(tx.query_row(sql, [], |r| r.get(0))?))
        .await
        .unwrap();
    let reader: bool = store
        .readers()
        .read(move |c| Ok(c.query_row(sql, [], |r| r.get(0))?))
        .await
        .unwrap();
    assert!(writer && reader);
}

#[tokio::test]
async fn optimize_runs_and_close_waits_for_queued_writes() {
    let (dir, store) = temp_store();
    store.optimize().await.unwrap();
    store
        .writer()
        .write(|tx| set_setting(tx, &SettingScope::App, "ui.tabs", "[]"))
        .await
        .unwrap();
    store.close().unwrap();
    let again = Store::open(&dir.path().join("mrvmail.sqlite"), "0.1.0").unwrap();
    let value = again
        .readers()
        .read(|c| get_setting(c, &SettingScope::App, "ui.tabs"))
        .await
        .unwrap();
    assert_eq!(value.as_deref(), Some("[]"));
}

#[test]
fn blobs_live_beside_the_database_file() {
    let (dir, store) = temp_store();
    assert_eq!(store.blobs().root(), dir.path().join("blobs"));
    let hash = store.blobs().put(b"Subject: hi\r\n\r\n").unwrap();
    assert!(dir.path().join("blobs/tmp").is_dir());
    assert!(crate::path_for(&dir.path().join("blobs"), &hash).is_file());
}
