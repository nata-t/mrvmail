//! Opening the core on a fresh data folder.
#![allow(clippy::unwrap_used)]

use mrv_core::Core;
use mrv_testkit::TempDataDir;

#[tokio::test]
async fn opens_a_fresh_data_dir() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();

    let info = core.info().await.unwrap();
    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(info.data_dir, dir.path().display().to_string());
    assert_eq!(info.schema_version, 10);
    assert!(info.db_size_bytes > 0);
    assert!(dir.path().join("mrvmail.sqlite").exists());
    core.shutdown().unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn creates_the_data_dir_private_to_the_user() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDataDir::new();
    let mut config = dir.config();
    config.data_dir = config.data_dir.join("nested");
    Core::open(config.clone()).unwrap();
    let mode = std::fs::metadata(&config.data_dir)
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[tokio::test]
async fn reopening_keeps_the_schema() {
    let dir = TempDataDir::new();
    Core::open(dir.config()).unwrap().shutdown().unwrap();
    let core = Core::open(dir.config()).unwrap();
    assert_eq!(core.info().await.unwrap().schema_version, 10);
}

#[cfg(unix)]
#[tokio::test]
async fn tightens_an_existing_data_dir_others_can_read() {
    use std::os::unix::fs::PermissionsExt;

    // The webview engine creates Tauri's app data folder (mode 0775) before we see it.
    let dir = TempDataDir::new();
    let data_dir = dir.path().join("existing");
    std::fs::create_dir(&data_dir).unwrap();
    std::fs::set_permissions(&data_dir, std::fs::Permissions::from_mode(0o775)).unwrap();

    let mut config = dir.config();
    config.data_dir = data_dir.clone();
    Core::open(config).unwrap();
    let mode = std::fs::metadata(&data_dir).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}
