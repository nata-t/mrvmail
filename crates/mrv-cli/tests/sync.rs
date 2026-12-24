//! `mrv sync folders` through the real binary.
#![allow(clippy::unwrap_used)]

use std::process::Command;

#[test]
fn sync_folders_for_an_unknown_account_fails_clearly() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .arg("--data-dir")
        .arg(dir.path())
        .args(["sync", "folders", "42"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("has no Incoming server"), "{stderr}");
}
