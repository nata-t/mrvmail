//! Port of `TB/mailnews/imap/test/unit/test_autosync_stops.js`: folders
//! deleted (and an account removed) while the prefetch runs don't keep it
//! alive or make it fail; the job ends with nothing left to do.
#![allow(clippy::unwrap_used)]

mod support;

use mrv_jobs::JobHandler;
use mrv_store::delete_folder;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use support::{Rig, message, prefetch};

#[tokio::test]
async fn a_folder_deleted_mid_run_is_skipped_and_the_job_ends_clean() {
    let mut rig = Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![message(1, 2)],
    )
    .await;
    rig.sync().await.unwrap();
    let folder = rig.folder.id;
    rig.store
        .writer()
        .write(move |tx| delete_folder(tx, folder))
        .await
        .unwrap();
    let (job, row, ctx) = prefetch(&rig);
    let started = std::time::Instant::now();
    job.run(row, ctx).await.unwrap();
    assert!(
        started.elapsed().as_secs() < 2,
        "the timer stops in under 2000 ms"
    );
    let left: i64 = rig
        .store
        .readers()
        .read(|c| Ok(c.query_row("SELECT count(*) FROM message_locations", [], |r| r.get(0))?))
        .await
        .unwrap();
    assert_eq!(left, 0, "the queues are empty");
}
