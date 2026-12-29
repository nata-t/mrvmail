//! Every transition of `next_state`.
use mrv_types::ConnectionState as S;

use super::SupervisorEffect as E;
use super::SupervisorInput as I;
use super::*;

const AT: i64 = 1_000;

fn transient() -> SupervisorInput {
    I::PassFailed {
        class: RetryClass::Transient,
        retry_at: AT,
    }
}

#[test]
fn network_loss_stops_everything_from_any_state() {
    for state in [
        S::Connecting,
        S::Idle,
        S::Polling,
        S::Reconnecting { retry_at: AT },
        S::NeedsAuth,
    ] {
        assert_eq!(
            next_state(state, I::NetworkLost),
            (S::Offline, vec![E::StopPush, E::WaitForNetwork]),
            "{state:?}"
        );
    }
}

#[test]
fn offline_ignores_late_results_and_connects_at_once_when_back() {
    let late = [I::PassSucceeded { push: true }, transient(), I::IdleLost];
    for input in late {
        assert_eq!(
            next_state(S::Offline, input),
            (S::Offline, vec![E::WaitForNetwork])
        );
    }
    assert_eq!(
        next_state(S::Offline, I::NetworkBack),
        (S::Connecting, vec![E::ResetBackoff, E::ConnectNow])
    );
    assert_eq!(
        next_state(S::Idle, I::NetworkBack),
        (S::Idle, vec![]),
        "already online"
    );
}

#[test]
fn a_pass_ends_in_idle_polling_or_a_retry() {
    let up = |push| next_state(S::Connecting, I::PassSucceeded { push });
    assert_eq!(up(true), (S::Idle, vec![E::ResetBackoff]));
    assert_eq!(up(false), (S::Polling, vec![E::ResetBackoff]));
    assert_eq!(
        next_state(S::Idle, transient()),
        (S::Reconnecting { retry_at: AT }, vec![E::RetryAt(AT)])
    );
}

#[test]
fn a_refused_login_or_certificate_waits_for_the_user() {
    let fail = |class| {
        next_state(
            S::Connecting,
            I::PassFailed {
                class,
                retry_at: AT,
            },
        )
    };
    assert_eq!(
        fail(RetryClass::NeedsAuth),
        (S::NeedsAuth, vec![E::StopPush, E::WaitForUser])
    );
    assert_eq!(
        fail(RetryClass::Fatal),
        (S::Failed, vec![E::StopPush, E::WaitForUser])
    );
}

#[test]
fn a_dead_idle_connection_reconnects_now() {
    assert_eq!(
        next_state(S::Idle, I::IdleLost),
        (S::Connecting, vec![E::StopPush, E::ConnectNow])
    );
}
