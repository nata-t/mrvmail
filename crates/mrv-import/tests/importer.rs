//! The import driver on every source kind, against a real store.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mrv_import::{
    ImportError, ImportProgress, ImportReport, ImportSource, NoProgress, ProgressSink, import,
};
use mrv_mailbox::{MailboxService, NoEvents};
use mrv_store::Store;
use mrv_testkit::TempDataDir;
use mrv_types::CancelToken;

struct Fixture {
    dir: TempDataDir,
    store: Arc<Store>,
    mailbox: MailboxService,
}

fn fixture() -> Fixture {
    let dir = TempDataDir::new();
    let store = Arc::new(Store::open(&dir.path().join("mrvmail.sqlite"), "test").unwrap());
    let mailbox = MailboxService::new(Arc::clone(&store), Arc::new(NoEvents));
    Fixture {
        dir,
        store,
        mailbox,
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mrv-testkit/fixtures")
}

/// An mbox with three messages; the first is marked read by Thunderbird.
fn write_mbox(path: &Path) {
    let message = |n: u32, status: &str| {
        format!(
            "From - Sat Jan  1 00:00:00 2000\r\nSubject: Note {n}\r\nMessage-ID: <n{n}@x.invalid>\r\n{status}\r\nBody {n}\r\n\r\n"
        )
    };
    let text = message(1, "X-Mozilla-Status: 0001\r\n") + &message(2, "") + &message(3, "");
    fs::write(path, text).unwrap();
}

async fn run(f: &Fixture, source: ImportSource) -> Result<ImportReport, ImportError> {
    import(&f.mailbox, &source, &NoProgress, &CancelToken::new()).await
}

/// `name: total/unread [flags]` for every folder, in tree order.
async fn folders(f: &Fixture) -> Vec<String> {
    f.store
        .readers()
        .read(|c| {
            let mut stmt = c.prepare(
                "SELECT name, total_count, unread_count, flags FROM folders ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(format!(
                    "{}: {}/{} {:#x}",
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, u32>(3)?
                ))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn an_mbox_becomes_one_folder_named_after_the_file() {
    let f = fixture();
    let path = f.dir.path().join("Inbox");
    write_mbox(&path);
    let report = run(&f, ImportSource::Mbox(path)).await.unwrap();
    assert_eq!((report.imported, report.skipped, report.folders), (3, 0, 1));
    assert_eq!(folders(&f).await, ["Inbox: 3/2 0x1004"]);
}

#[tokio::test]
async fn importing_the_same_mbox_again_skips_everything() {
    let f = fixture();
    let path = f.dir.path().join("Notes");
    write_mbox(&path);
    run(&f, ImportSource::Mbox(path.clone())).await.unwrap();
    let again = run(&f, ImportSource::Mbox(path)).await.unwrap();
    assert_eq!((again.imported, again.skipped), (0, 3));
    assert_eq!(folders(&f).await, ["Notes: 3/2 0x4"]);
}

#[tokio::test]
async fn eml_files_and_a_maildir_import_with_their_flags() {
    let f = fixture();
    run(&f, ImportSource::Eml(fixtures().join("eml")))
        .await
        .unwrap();
    run(&f, ImportSource::Maildir(fixtures().join("maildir")))
        .await
        .unwrap();
    // Maildir: S and FRS are read; P and the message in new/ are not.
    assert_eq!(folders(&f).await, ["eml: 2/2 0x4", "maildir: 4/2 0x4"]);
}

#[tokio::test]
async fn local_folders_keep_their_tree() {
    let f = fixture();
    let root = f.dir.path().join("Local Folders");
    fs::create_dir_all(root.join("Inbox.sbd")).unwrap();
    write_mbox(&root.join("Inbox"));
    write_mbox(&root.join("Inbox.sbd/Work"));
    fs::write(root.join("Trash"), b"").unwrap();
    fs::write(root.join("Trash.msf"), b"").unwrap();
    let report = run(&f, ImportSource::TbLocalFolders(root)).await.unwrap();
    assert_eq!((report.imported, report.folders), (6, 3));
    assert_eq!(
        folders(&f).await,
        ["Inbox: 3/2 0x1004", "Work: 3/2 0x4", "Trash: 0/0 0x104"]
    );
}

#[tokio::test]
async fn a_cancelled_import_commits_nothing_more() {
    let f = fixture();
    let path = f.dir.path().join("Inbox");
    write_mbox(&path);
    let cancel = CancelToken::new();
    cancel.cancel();
    let report = import(&f.mailbox, &ImportSource::Mbox(path), &NoProgress, &cancel)
        .await
        .unwrap();
    assert!(report.cancelled);
    assert_eq!(report.imported, 0);
}

#[derive(Default)]
struct Recorder(Mutex<Vec<ImportProgress>>);

impl ProgressSink for Recorder {
    fn progress(&self, progress: ImportProgress) {
        self.0.lock().unwrap().push(progress);
    }
}

#[tokio::test]
async fn progress_ends_at_the_total_size() {
    let f = fixture();
    let path = f.dir.path().join("Inbox");
    write_mbox(&path);
    let size = fs::metadata(&path).unwrap().len();
    let sink = Recorder::default();
    import(
        &f.mailbox,
        &ImportSource::Mbox(path),
        &sink,
        &CancelToken::new(),
    )
    .await
    .unwrap();
    let last = *sink.0.lock().unwrap().last().unwrap();
    assert_eq!(
        (last.bytes_done, last.bytes_total, last.messages),
        (size, size, 3)
    );
}

#[tokio::test]
async fn a_file_that_is_not_an_mbox_is_an_error() {
    let f = fixture();
    let path = f.dir.path().join("notes.txt");
    fs::write(&path, b"just some text\n").unwrap();
    let result = run(&f, ImportSource::Mbox(path)).await;
    assert!(matches!(result, Err(ImportError::MboxMalformed)));
}

#[tokio::test]
async fn a_missing_source_is_an_error_for_every_kind() {
    let f = fixture();
    let nowhere = f.dir.path().join("nowhere");
    for source in [
        ImportSource::Mbox(nowhere.clone()),
        ImportSource::Eml(nowhere.clone()),
        ImportSource::Maildir(nowhere.clone()),
        ImportSource::TbLocalFolders(nowhere.clone()),
    ] {
        assert!(matches!(run(&f, source).await, Err(ImportError::Io(_))));
    }
}

#[tokio::test]
async fn import_uses_the_localized_reply_prefixes_from_settings() {
    let f = fixture();
    f.store
        .writer()
        .write(|tx| {
            mrv_store::set_setting(
                tx,
                &mrv_store::SettingScope::App,
                "threading.localized_re",
                "\"AW\"",
            )
        })
        .await
        .unwrap();
    let path = f.dir.path().join("Inbox");
    fs::write(
        &path,
        "From - \r\nSubject: AW: Lunch\r\nMessage-ID: <aw@x.invalid>\r\n\r\nBody\r\n",
    )
    .unwrap();
    run(&f, ImportSource::Mbox(path)).await.unwrap();
    let (key, flags): (String, u32) = f
        .store
        .readers()
        .read(|c| {
            Ok(
                c.query_row("SELECT subject_key, flags FROM messages", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?,
            )
        })
        .await
        .unwrap();
    assert_eq!((key.as_str(), flags & 0x10), ("Lunch", 0x10));
}
