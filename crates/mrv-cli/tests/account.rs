//! `mrv account` through the real binary. Paths that reach the system
//! keychain are tested in-crate with a `MemoryStore`.
#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn set_password_for_an_unknown_account_fails_before_reading_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .arg("--data-dir")
        .arg(dir.path())
        .args(["account", "set-password", "42", "--role", "incoming"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A closed pipe is fine: the command fails before it reads.
    let _ = child.stdin.take().unwrap().write_all(b"piped-secret\n");
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("has no Incoming server"), "{stderr}");
    assert!(!stderr.contains("piped-secret"));
}

#[test]
fn set_password_needs_a_role() {
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .args(["account", "set-password", "1"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--role"));
}

#[test]
fn discover_rejects_a_bad_address_before_any_lookup() {
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .args(["account", "discover", "not-an-address", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not an email address"), "{stderr}");
}
