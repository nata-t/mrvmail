//! Reconnecting (10.3.5): a connection dropped mid-sync is retried after a
//! backoff and the next pass resyncs everything; while the network is down
//! nothing is tried, and it connects at once when it is back.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use mrv_net::Connectivity;
use mrv_sync::{Backoff, SupervisorConfig};
use mrv_testkit::fake_imap::{FakeImap, Fault, Profile};
use mrv_types::ConnectionState;
use support::{Rig, message, supervise_with, until};
use tokio::sync::watch;

fn quick_backoff() -> SupervisorConfig {
    SupervisorConfig {
        backoff: Backoff::new(Duration::from_millis(50), Duration::from_millis(200)),
        ..SupervisorConfig::default()
    }
}

#[tokio::test]
async fn a_dropped_connection_is_retried_and_everything_resyncs() {
    let messages: Vec<_> = (1..=30).map(|n| message(n, 20)).collect();
    let rig = Rig::start(FakeImap::profile(Profile::ModernDovecot), messages).await;
    rig.faults.arm(Fault::DropAfterBytes(3_000));
    let (events, _ingested, _handle) = supervise_with(&rig, None, quick_backoff());
    let reconnecting = || {
        let states = events.states.lock().unwrap();
        states
            .iter()
            .any(|s| matches!(s, ConnectionState::Reconnecting { .. }))
    };
    until(reconnecting).await;
    rig.faults.clear();
    until(|| events.states.lock().unwrap().last() == Some(&ConnectionState::Idle)).await;
    let (stored, _) = rig.counts().await;
    assert_eq!(
        stored, 30,
        "the pass after the reconnect synced every message"
    );
}

#[tokio::test]
async fn offline_tries_nothing_and_online_connects_at_once() {
    let rig = Rig::start(
        FakeImap::profile(Profile::ModernDovecot),
        vec![message(1, 1)],
    )
    .await;
    let (network, receiver) = watch::channel(Connectivity::Offline);
    let (events, mut ingested, _handle) = supervise_with(&rig, Some(receiver), quick_backoff());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(ingested.try_recv().is_err(), "no sync while offline");
    assert_eq!(
        *events.states.lock().unwrap(),
        [ConnectionState::Connecting, ConnectionState::Offline]
    );

    network.send_replace(Connectivity::Online);
    let started = tokio::time::Instant::now();
    tokio::time::timeout(Duration::from_secs(3), ingested.recv())
        .await
        .expect("synced as soon as the network is back")
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(3));

    network.send_replace(Connectivity::Offline);
    until(|| events.states.lock().unwrap().last() == Some(&ConnectionState::Offline)).await;
}
