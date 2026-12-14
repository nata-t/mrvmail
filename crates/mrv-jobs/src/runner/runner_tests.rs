use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::time::Duration;

use mrv_store::Store;
use mrv_types::JobId;

use super::*;
use crate::{CANCELLED, JobRow, JobState, NewJob, claim_next, enqueue, find_job};

/// A clock tests move by hand.
#[derive(Default)]
struct TestClock(AtomicI64);

impl Clock for TestClock {
    fn now(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Fails its first `failures` runs, then succeeds.
struct Flaky {
    failures: u32,
    runs: AtomicU32,
}

impl JobHandler for Flaky {
    fn kind(&self) -> &'static str {
        "flaky"
    }
    fn run(&self, _job: JobRow, _ctx: JobContext) -> JobFuture<'_> {
        let run = self.runs.fetch_add(1, Ordering::SeqCst) + 1;
        Box::pin(async move {
            if run <= self.failures {
                Err(format!("failure {run}"))
            } else {
                Ok(())
            }
        })
    }
}

/// Runs until cancelled.
struct Endless;

impl JobHandler for Endless {
    fn kind(&self) -> &'static str {
        "endless"
    }
    fn run(&self, _job: JobRow, ctx: JobContext) -> JobFuture<'_> {
        Box::pin(async move {
            while !ctx.cancel.is_cancelled() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            Ok(())
        })
    }
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("db.sqlite"), "test").unwrap();
    (dir, store)
}

fn config(clock: &Arc<TestClock>) -> RunnerConfig {
    RunnerConfig {
        workers: 2,
        idle_poll: Duration::from_millis(10),
        clock: Arc::clone(clock) as Arc<dyn Clock>,
        ..RunnerConfig::default()
    }
}

/// Moves the clock 5 seconds every 10 ms until the job reaches `state`.
async fn wait_for(store: &Store, clock: &TestClock, id: JobId, state: JobState) -> JobRow {
    for _ in 0..500 {
        let job = store
            .writer()
            .write(move |tx| find_job(tx, id))
            .await
            .unwrap()
            .unwrap();
        if job.state == state {
            return job;
        }
        clock.0.fetch_add(5, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("job {id:?} never reached {state:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_that_fails_twice_then_succeeds_ends_done() {
    let (_dir, store) = store();
    let clock = Arc::new(TestClock::default());
    let flaky = Arc::new(Flaky {
        failures: 2,
        runs: AtomicU32::new(0),
    });
    let runner = JobRunner::start(
        store.writer().clone(),
        vec![flaky.clone() as Arc<dyn JobHandler>],
        config(&clock),
    )
    .await
    .unwrap();
    let id = runner.enqueue("flaky", "{}".into(), 100).await.unwrap();
    let job = wait_for(&store, &clock, id, JobState::Done).await;
    assert_eq!((flaky.runs.load(Ordering::SeqCst), job.attempts), (3, 2));
    assert_eq!(job.last_error, None);
    runner.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_kind_nobody_handles_ends_failed_with_a_clear_error() {
    let (_dir, store) = store();
    let clock = Arc::new(TestClock::default());
    let runner = JobRunner::start(store.writer().clone(), vec![], config(&clock))
        .await
        .unwrap();
    let id = runner.enqueue("mystery", "{}".into(), 100).await.unwrap();
    let job = wait_for(&store, &clock, id, JobState::Failed).await;
    assert_eq!(
        job.last_error.as_deref(),
        Some("no handler for job kind `mystery`")
    );
    runner.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_a_running_job_stops_it_for_good() {
    let (_dir, store) = store();
    let clock = Arc::new(TestClock::default());
    let runner = JobRunner::start(
        store.writer().clone(),
        vec![Arc::new(Endless) as Arc<dyn JobHandler>],
        config(&clock),
    )
    .await
    .unwrap();
    let id = runner.enqueue("endless", "{}".into(), 100).await.unwrap();
    wait_for(&store, &clock, id, JobState::Running).await;
    assert!(runner.cancel(id).await.unwrap());
    let job = wait_for(&store, &clock, id, JobState::Failed).await;
    assert_eq!(
        (job.attempts, job.last_error.as_deref()),
        (0, Some(CANCELLED))
    );
    runner.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_cut_off_last_time_runs_when_the_runner_starts() {
    let (_dir, store) = store();
    let id = store
        .writer()
        .write(|tx| {
            let id = enqueue(
                tx,
                &NewJob {
                    kind: "flaky",
                    payload: "{}",
                    priority: 100,
                    run_after: 0,
                },
                0,
            )?;
            claim_next(tx, 0)?; // running when the app "crashed"
            Ok(id)
        })
        .await
        .unwrap();
    let clock = Arc::new(TestClock::default());
    let flaky = Arc::new(Flaky {
        failures: 0,
        runs: AtomicU32::new(0),
    });
    let runner = JobRunner::start(
        store.writer().clone(),
        vec![flaky as Arc<dyn JobHandler>],
        config(&clock),
    )
    .await
    .unwrap();
    wait_for(&store, &clock, id, JobState::Done).await;
    runner.shutdown().await;
}

#[test]
fn there_is_always_at_least_one_worker() {
    assert!(default_workers() >= 1);
}

/// Records every ending the runner announces.
#[derive(Default)]
struct Endings(std::sync::Mutex<Vec<(JobId, bool, Option<String>)>>);

impl crate::JobEvents for Endings {
    fn job_progress(&self, _: crate::JobRef<'_>, _: u64, _: u64) {}
    fn job_finished(&self, job: crate::JobRef<'_>, error: Option<&str>) {
        let ending = (job.id, error.is_none(), error.map(str::to_owned));
        self.0.lock().unwrap().push(ending);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn every_run_announces_how_it_ended() {
    let (_dir, store) = store();
    let clock = Arc::new(TestClock::default());
    let endings = Arc::new(Endings::default());
    let flaky = Arc::new(Flaky {
        failures: 1,
        runs: AtomicU32::new(0),
    });
    let config = RunnerConfig {
        events: endings.clone(),
        ..config(&clock)
    };
    let runner = JobRunner::start(
        store.writer().clone(),
        vec![flaky as Arc<dyn JobHandler>],
        config,
    )
    .await
    .unwrap();
    let id = runner.enqueue("flaky", "{}".into(), 100).await.unwrap();
    wait_for(&store, &clock, id, JobState::Done).await;
    runner.shutdown().await;
    let seen = endings.0.lock().unwrap().clone();
    assert_eq!(
        seen,
        [(id, false, Some("failure 1".to_owned())), (id, true, None)]
    );
}
