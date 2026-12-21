use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures_util::FutureExt;
use tokio::time::{Instant, sleep};

use super::*;

type Lookup = BoxFuture<'static, Result<&'static str, &'static str>>;

/// Settles with `result` after `ms` milliseconds.
fn after(ms: u64, result: Result<&'static str, &'static str>) -> Lookup {
    async move {
        sleep(Duration::from_millis(ms)).await;
        result
    }
    .boxed()
}

/// Never settles; sets the flag when it is dropped.
fn forever(dropped: Arc<AtomicBool>) -> Lookup {
    struct OnDrop(Arc<AtomicBool>);
    impl Drop for OnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    async move {
        let _guard = OnDrop(dropped);
        std::future::pending::<()>().await;
        Ok("never")
    }
    .boxed()
}

// Ported from test_accountCreationUtils.js test_promiseFirstSuccessful_success
#[tokio::test(start_paused = true)]
async fn test_promise_first_successful_success() {
    let dropped = Arc::new(AtomicBool::new(false));
    let queue = vec![
        after(10, Err("first failed")),
        after(20, Ok("second ftw")),
        forever(dropped.clone()),
    ];
    assert_eq!(first_successful(queue).await, Ok((1, "second ftw")));
    assert!(
        dropped.load(Ordering::SeqCst),
        "the rest should be cancelled"
    );
}

// Ported from test_accountCreationUtils.js test_promiseFirstSuccessful_allFailed
#[tokio::test(start_paused = true)]
async fn test_promise_first_successful_all_failed() {
    // The second fails first; the errors still come in list order.
    let queue = vec![after(20, Err("first")), after(10, Err("second"))];
    assert_eq!(first_successful(queue).await, Err(vec!["first", "second"]));
}

// Ported from test_accountCreationUtils.js test_promiseFirstSuccessful_cleanupRemainingFailures
#[tokio::test(start_paused = true)]
async fn test_promise_first_successful_cleanup_remaining_failures() {
    let queue = vec![
        after(10, Err("first failed")),
        after(30, Ok("second ftw")),
        after(20, Err("third failed")),
    ];
    assert_eq!(first_successful(queue).await, Ok((1, "second ftw")));
}

#[tokio::test(start_paused = true)]
async fn a_faster_lower_priority_success_waits_for_a_higher_one() {
    let start = Instant::now();
    let queue = vec![after(100, Ok("isp")), after(10, Ok("ispdb"))];
    assert_eq!(first_successful(queue).await, Ok((0, "isp")));
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}

#[tokio::test(start_paused = true)]
async fn a_lower_priority_success_wins_once_the_higher_ones_fail() {
    let start = Instant::now();
    let queue = vec![
        after(50, Err("isp")),
        after(10, Ok("ispdb")),
        after(500, Ok("mx")),
    ];
    assert_eq!(first_successful(queue).await, Ok((1, "ispdb")));
    assert_eq!(start.elapsed(), Duration::from_millis(50));
}

#[tokio::test(start_paused = true)]
async fn all_futures_run_at_once() {
    let start = Instant::now();
    let queue = vec![
        after(100, Err("a")),
        after(100, Err("b")),
        after(100, Err("c")),
    ];
    assert!(first_successful(queue).await.is_err());
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}

#[tokio::test]
async fn an_empty_list_fails_with_no_errors() {
    assert_eq!(
        first_successful::<(), ()>(Vec::new()).await,
        Err(Vec::new())
    );
}
