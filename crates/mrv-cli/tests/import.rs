//! `mrv import` end to end: the real binary on a generated 1,000-message mbox.
#![allow(clippy::unwrap_used)]

use std::fmt::Write;
use std::path::Path;
use std::process::Command;

fn write_mbox(path: &Path, count: usize) {
    let mut text = String::new();
    for n in 0..count {
        let _ = write!(
            text,
            "From - Sat Jan  1 00:00:00 2000\r\nFrom: ann@example.invalid\r\nSubject: Message {n}\r\n\
             Message-ID: <cli-{n}@example.invalid>\r\n\r\nBody {n}\r\n\r\n"
        );
    }
    std::fs::write(path, text).unwrap();
}

fn mrv_import(data_dir: &Path, mbox: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .arg("--data-dir")
        .arg(data_dir)
        .args(["import", "--kind", "mbox"])
        .arg(mbox)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn importing_a_thousand_messages_prints_the_summary() {
    let dir = tempfile::tempdir().unwrap();
    let mbox = dir.path().join("Archive");
    write_mbox(&mbox, 1_000);
    let data = dir.path().join("data");

    assert_eq!(
        mrv_import(&data, &mbox),
        "imported 1000, skipped 0 (1 folder)\n"
    );
    assert_eq!(
        mrv_import(&data, &mbox),
        "imported 0, skipped 1000 (1 folder)\n"
    );
}

#[test]
fn a_missing_path_fails_with_a_message() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .arg("--data-dir")
        .arg(dir.path().join("data"))
        .args(["import", "--kind", "maildir"])
        .arg(dir.path().join("nowhere"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not read the mailbox"));
}

#[test]
fn threads_rebuild_reports_threads_and_messages() {
    let dir = tempfile::tempdir().unwrap();
    let mbox = dir.path().join("Archive");
    write_mbox(&mbox, 5);
    let data = dir.path().join("data");
    mrv_import(&data, &mbox);
    let output = Command::new(env!("CARGO_BIN_EXE_mrv"))
        .arg("--data-dir")
        .arg(&data)
        .args(["threads", "rebuild", "--account", "1"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "rebuilt 5 threads from 5 messages\n"
    );
}
