use std::sync::{Arc, Mutex};
use std::time::Duration;

use mrv_store::Store;
use mrv_types::JobId;

use super::*;
use crate::{NewJob, enqueue};

#[derive(Default)]
struct Recorder(Mutex<Vec<(u64, u64)>>);

impl JobEvents for Recorder {
    fn job_progress(&self, _: JobRef<'_>, done: u64, total: u64) {
        self.0.lock().unwrap().push((done, total));
    }
    fn job_finished(&self, _: JobRef<'_>, _: Option<&str>) {}
}

async fn saved(store: &Store, id: JobId) -> (Option<i64>, Option<i64>) {
    store
        .writer()
        .write(move |tx| {
            Ok(tx.query_row(
                "SELECT progress_done, progress_total FROM jobs WHERE id = ?1",
                [id.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .await
        .unwrap()
}

async fn enqueued(store: &Store) -> JobId {
    let job = NewJob {
        kind: "import_mailbox",
        payload: "{}",
        priority: 100,
        run_after: 0,
    };
    store
        .writer()
        .write(move |tx| enqueue(tx, &job, 0))
        .await
        .unwrap()
}

// ANCHOR: throttle_test
/// Progress every 10 ms for one second: the row changes at 0 ms and 500 ms
/// and on the final call; events go out every 100 ms plus the final one.
#[tokio::test(start_paused = true)]
async fn progress_is_throttled_but_the_final_value_always_lands() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    let id = enqueued(&store).await;
    let events = Arc::new(Recorder::default());
    let reporter = ProgressReporter::new(
        id,
        "import_mailbox".into(),
        store.writer().clone(),
        events.clone(),
    );

    for done in 0..100 {
        reporter.report(done, 100).await.unwrap();
        if done == 49 {
            assert_eq!(
                saved(&store, id).await,
                (Some(0), Some(100)),
                "not saved again before 500 ms"
            );
        }
        tokio::time::advance(Duration::from_millis(10)).await;
    }
    assert_eq!(saved(&store, id).await, (Some(50), Some(100)));
    reporter.report(100, 100).await.unwrap();
    assert_eq!(saved(&store, id).await, (Some(100), Some(100)));

    let announced: Vec<u64> = events
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(done, _)| *done)
        .collect();
    assert_eq!(announced, [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
}
// ANCHOR_END: throttle_test
