use std::time::Duration;

use mrv_testkit::fake_oauth::FakeOAuthOptions;
use mrv_types::CancelToken;

use super::*;
use crate::oauth::harness_tests::{HOUR, Harness, harness, jump, refreshes};

/// Waits (in real time) until the fake server has seen `count` refreshes.
async fn until_refreshes(h: &Harness, count: u32) {
    for _ in 0..200 {
        if refreshes(h) >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("expected {count} refreshes, saw {}", refreshes(h));
}

/// Lets the refresher react to a clock jump.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(100)).await;
}

#[tokio::test]
async fn the_token_is_refreshed_five_minutes_before_it_expires() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    let first_expiry = h.manager.expires_at().await.unwrap();
    let cancel = CancelToken::new();
    let task = spawn_refresher(h.manager.clone(), cancel.clone());
    settle().await;
    jump(Duration::from_secs(3600 - 300 - 5)).await;
    settle().await;
    assert_eq!(refreshes(&h), 1, "too early");
    jump(Duration::from_secs(10)).await;
    until_refreshes(&h, 2).await;
    assert!(
        tokio::time::Instant::now() < first_expiry,
        "refreshed before expiry"
    );
    assert!(h.manager.expires_at().await.unwrap() > first_expiry);
    cancel.cancel();
    task.await.unwrap();
}

#[tokio::test]
async fn cancelling_stops_the_refresher() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    let cancel = CancelToken::new();
    let task = spawn_refresher(h.manager.clone(), cancel.clone());
    cancel.cancel();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap();
    jump(HOUR * 2).await;
    settle().await;
    assert_eq!(refreshes(&h), 1);
}

#[tokio::test]
async fn a_revoked_grant_is_retried_later_not_in_a_loop() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    h.server.revoke_grants();
    let cancel = CancelToken::new();
    let task = spawn_refresher(h.manager.clone(), cancel.clone());
    settle().await;
    jump(HOUR).await;
    until_refreshes(&h, 2).await;
    settle().await;
    assert_eq!(refreshes(&h), 2, "waits MIN_GAP before trying again");
    cancel.cancel();
    task.await.unwrap();
}

#[test]
fn a_short_lived_token_waits_at_least_the_minimum_gap() {
    let now = tokio::time::Instant::now();
    let soon = next_refresh(Some(now + Duration::from_secs(60))).unwrap();
    assert!(soon >= now + MIN_GAP);
    assert!(next_refresh(None).is_none());
}
