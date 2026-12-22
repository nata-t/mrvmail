use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::testing::FakeMxResolver;

static BROKEN_BUILDS: AtomicUsize = AtomicUsize::new(0);
static GOOD_BUILDS: AtomicUsize = AtomicUsize::new(0);
static UNUSED_BUILDS: AtomicUsize = AtomicUsize::new(0);

fn unused() -> Result<FakeMxResolver, DnsError> {
    UNUSED_BUILDS.fetch_add(1, Ordering::SeqCst);
    Err(DnsError::Setup("never read".into()))
}

fn broken() -> Result<FakeMxResolver, DnsError> {
    BROKEN_BUILDS.fetch_add(1, Ordering::SeqCst);
    Err(DnsError::Setup("no /etc/resolv.conf".into()))
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "it stands in for `HickoryMxResolver::from_system`"
)]
fn good() -> Result<FakeMxResolver, DnsError> {
    GOOD_BUILDS.fetch_add(1, Ordering::SeqCst);
    Ok(FakeMxResolver::new().with("example.com", 10, "mx.example.com"))
}

#[tokio::test]
async fn nothing_is_built_until_the_first_lookup() {
    let _dns = LazyMxResolver::new(unused);
    assert_eq!(UNUSED_BUILDS.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_unreadable_config_fails_only_the_lookup_and_is_retried() {
    let dns = LazyMxResolver::new(broken);
    let before = BROKEN_BUILDS.load(Ordering::SeqCst);
    assert!(matches!(
        dns.mx("example.com").await,
        Err(DnsError::Setup(_))
    ));
    assert!(matches!(
        dns.mx("example.com").await,
        Err(DnsError::Setup(_))
    ));
    assert!(BROKEN_BUILDS.load(Ordering::SeqCst) >= before + 2);
}

#[tokio::test]
async fn a_working_resolver_is_built_once_and_answers() {
    let dns = LazyMxResolver::new(good);
    let before = GOOD_BUILDS.load(Ordering::SeqCst);
    let first = dns.mx("example.com").await.unwrap();
    let second = dns.mx("example.com").await.unwrap();
    assert_eq!(first, second);
    assert_eq!(first[0].host, "mx.example.com");
    assert_eq!(GOOD_BUILDS.load(Ordering::SeqCst), before + 1);
}
