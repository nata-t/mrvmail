//! Opening and saving attachments through the core (`AttachmentInfo.sys.mjs`):
//! the cache, unique names, empty attachments, programs that ask first, and
//! Save all next to existing files.
#![allow(clippy::unwrap_used)]

#[path = "support/core_with.rs"]
mod support;

use std::fmt::Write;
use std::path::Path;

use mrv_core::{AttachmentOpen, Core, CoreError};
use mrv_mailbox::RawMessage;
use mrv_testkit::TempDataDir;
use mrv_types::MessageId;

use support::core_with;

/// A message with a body and the given (file name, content) attachments.
fn with_attachments(n: u32, files: &[(&str, &str)]) -> RawMessage {
    let mut raw = format!(
        "From: a@x.example\r\nSubject: Files {n}\r\nMessage-ID: <f{n}@x.example>\r\n\
         MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n\
         --B\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n"
    );
    for (name, content) in files {
        write!(
            raw,
            "--B\r\nContent-Type: text/plain\r\n\
             Content-Disposition: attachment; filename=\"{name}\"\r\n\r\n{content}\r\n"
        )
        .unwrap();
    }
    raw.push_str("--B--\r\n");
    RawMessage::from(raw.into_bytes())
}

/// Message 1: two names that differ only in case, and a shell script.
/// Message 2: an empty attachment.
async fn core() -> (TempDataDir, Core) {
    core_with(vec![
        with_attachments(
            1,
            &[
                ("notes.txt", "one"),
                ("NOTES.txt", "two"),
                ("run.sh", "echo hi"),
            ],
        ),
        with_attachments(2, &[("empty.txt", "")]),
    ])
    .await
}

async fn ids(core: &Core, message: i64) -> Vec<i64> {
    let detail = core.message_detail(MessageId(message)).await.unwrap();
    detail.attachments.iter().map(|a| a.id).collect()
}

fn ready(open: AttachmentOpen) -> std::path::PathBuf {
    match open {
        AttachmentOpen::Ready(path) => path,
        AttachmentOpen::NeedsConfirmation(name) => panic!("{name} asked for confirmation"),
    }
}

#[tokio::test]
async fn open_writes_uniquely_named_files_to_the_cache() {
    let (dir, core) = core().await;
    let ids = ids(&core, 1).await;
    let first = ready(core.prepare_open(ids[0], false).await.unwrap());
    let second = ready(core.prepare_open(ids[1], false).await.unwrap());
    let cache = dir.path().join("attachments-cache/1");
    assert_eq!(first, cache.join("notes.txt"));
    assert_eq!(second, cache.join("NOTES(1).txt"));
    assert_eq!(std::fs::read_to_string(&first).unwrap().trim_end(), "one");
    assert_eq!(std::fs::read_to_string(&second).unwrap().trim_end(), "two");
}

#[tokio::test]
async fn programs_ask_before_anything_is_written() {
    let (dir, core) = core().await;
    let script = ids(&core, 1).await[2];
    assert_eq!(
        core.prepare_open(script, false).await.unwrap(),
        AttachmentOpen::NeedsConfirmation("run.sh".into())
    );
    assert!(!dir.path().join("attachments-cache/1/run.sh").exists());
    let path = ready(core.prepare_open(script, true).await.unwrap());
    assert!(path.ends_with("attachments-cache/1/run.sh"));
}

#[tokio::test]
async fn empty_and_unknown_attachments_are_refused() {
    let (dir, core) = core().await;
    let empty = ids(&core, 2).await[0];
    let error = core.prepare_open(empty, false).await.unwrap_err();
    assert!(
        matches!(error, CoreError::EmptyAttachment(ref n) if n == "empty.txt"),
        "{error}"
    );
    let error = core
        .save_all_attachments(MessageId(2), dir.path().to_path_buf())
        .await
        .unwrap_err();
    assert!(matches!(error, CoreError::EmptyAttachment(_)), "{error}");
    let error = core.prepare_open(999, false).await.unwrap_err();
    assert!(
        matches!(error, CoreError::UnknownAttachment(999)),
        "{error}"
    );
}

#[tokio::test]
async fn save_writes_where_the_user_picked() {
    let (dir, core) = core().await;
    let target = dir.path().join("picked.txt");
    core.save_attachment(ids(&core, 1).await[1], target.clone())
        .await
        .unwrap();
    assert_eq!(std::fs::read_to_string(target).unwrap().trim_end(), "two");
}

#[tokio::test]
async fn save_all_never_replaces_an_existing_file() {
    let (dir, core) = core().await;
    let out = dir.path().join("out");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("notes.txt"), "mine").unwrap();
    let names = core
        .save_all_attachments(MessageId(1), out.clone())
        .await
        .unwrap();
    assert_eq!(names, ["notes(1).txt", "NOTES(1).txt", "run.sh"]);
    assert_eq!(read(&out, "notes.txt"), "mine");
    assert_eq!(read(&out, "notes(1).txt"), "one");
    assert_eq!(read(&out, "NOTES(1).txt"), "two");
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name))
        .unwrap()
        .trim_end()
        .to_owned()
}
