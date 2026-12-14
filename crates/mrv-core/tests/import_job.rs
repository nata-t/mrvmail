//! Imports run as jobs: progress reaches the event bus, and cancelling midway
//! keeps the batches already committed.
#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use mrv_core::{Core, CoreEvent};
use mrv_testkit::TempDataDir;
use mrv_types::{ImportSource, JobId, JobState};
use tokio::sync::broadcast::Receiver;

/// Ingest commits this many messages per transaction.
const BATCH: u32 = 1_000;

/// An mbox of `count` small messages, each its own thread.
fn write_mbox(dir: &Path, count: u32) -> PathBuf {
    let mut text = String::new();
    for n in 0..count {
        write!(
            text,
            "From - Mon Jan  1 00:00:00 2024\nMessage-ID: <m{n}@example.test>\n\
             From: Sender <sender@example.test>\nSubject: Message {n}\n\
             Date: Mon, 1 Jan 2024 00:00:00 +0000\n\nBody {n}\n\n"
        )
        .unwrap();
    }
    let path = dir.join("Archive");
    std::fs::write(&path, text).unwrap();
    path
}

/// The next event about `job`, skipping everything else.
async fn next_job_event(events: &mut Receiver<CoreEvent>, job: JobId) -> CoreEvent {
    let wait = async {
        loop {
            match events.recv().await.unwrap() {
                e @ (CoreEvent::JobProgress { job_id, .. }
                | CoreEvent::JobFinished { job_id, .. })
                    if job_id == job =>
                {
                    return e;
                }
                _ => {}
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(60), wait)
        .await
        .unwrap()
}

async fn imported(core: &Core) -> u32 {
    let roots = core.mailbox().list_folders().await.unwrap();
    roots
        .iter()
        .flat_map(|r| &r.children)
        .map(|f| f.total_count)
        .sum()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_job_reports_progress_and_finishes() {
    let dir = TempDataDir::new();
    let mbox = write_mbox(dir.path(), 2_500);
    let size = std::fs::metadata(&mbox).unwrap().len();
    let core = Core::open(dir.config()).unwrap();
    let mut events = core.events().subscribe();

    let job = core.start_import(&ImportSource::Mbox(mbox)).await.unwrap();
    let mut last = (0, 0);
    loop {
        match next_job_event(&mut events, job).await {
            CoreEvent::JobProgress {
                done, total, kind, ..
            } => {
                assert_eq!(kind, "import_mailbox");
                assert!(done >= last.0, "progress never goes back");
                last = (done, total);
            }
            CoreEvent::JobFinished { ok, error, .. } => {
                assert!(ok, "{error:?}");
                break;
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(last, (size, size), "the final value always arrives");
    assert_eq!(imported(&core).await, 2_500);
    let jobs = core.list_jobs(false).await.unwrap();
    assert_eq!(jobs[0].state, JobState::Done);
    assert_eq!(jobs[0].progress_done, Some(size));
    assert_eq!(core.list_jobs(true).await.unwrap(), []);
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_midway_keeps_the_committed_batches() {
    let dir = TempDataDir::new();
    let mbox = write_mbox(dir.path(), 20 * BATCH);
    let core = Core::open(dir.config()).unwrap();
    let mut events = core.events().subscribe();

    let job = core.start_import(&ImportSource::Mbox(mbox)).await.unwrap();
    // The first progress comes after the first batch is committed.
    let first = next_job_event(&mut events, job).await;
    assert!(matches!(first, CoreEvent::JobProgress { done, .. } if done > 0));
    assert!(core.cancel_job(job).await.unwrap());
    let finished = loop {
        if let e @ CoreEvent::JobFinished { .. } = next_job_event(&mut events, job).await {
            break e;
        }
    };
    let CoreEvent::JobFinished { ok, error, .. } = finished else {
        unreachable!()
    };
    assert!(!ok);
    assert_eq!(error.as_deref(), Some("cancelled"));

    let kept = imported(&core).await;
    assert!((BATCH..20 * BATCH).contains(&kept), "kept {kept}");
    assert_eq!(kept % BATCH, 0, "only whole batches are committed");
    let jobs = core.list_jobs(false).await.unwrap();
    assert_eq!(jobs[0].state, JobState::Failed);
    assert_eq!(jobs[0].last_error.as_deref(), Some("cancelled"));
    assert!(
        !core.cancel_job(job).await.unwrap(),
        "nothing left to cancel"
    );
}
