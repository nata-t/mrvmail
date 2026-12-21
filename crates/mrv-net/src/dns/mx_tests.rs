use super::*;
use crate::testing::FakeMxResolver;

#[tokio::test]
async fn the_lowest_preference_wins() {
    let dns = FakeMxResolver::new()
        .with("example.com", 20, "backup.example.com")
        .with("example.com", 5, "mx1.example.com")
        .with("example.com", 10, "mx2.example.com");
    let host = best_mx_host(&dns, "example.com").await.unwrap();
    assert_eq!(host, "mx1.example.com");
    assert_eq!(dns.asked(), ["example.com"]);
}

#[tokio::test]
async fn a_tie_keeps_the_first_listed() {
    let dns = FakeMxResolver::new()
        .with("bbc.co.uk", 10, "cluster1.eu.messagelabs.com")
        .with("bbc.co.uk", 10, "cluster1a.eu.messagelabs.com");
    let host = best_mx_host(&dns, "bbc.co.uk").await.unwrap();
    assert_eq!(host, "cluster1.eu.messagelabs.com");
}

#[tokio::test]
async fn records_without_a_host_are_skipped() {
    let dns = FakeMxResolver::new()
        .with("null.test", 0, "")
        .with("mixed.test", 0, "")
        .with("mixed.test", 50, "mx.mixed.test");
    assert!(matches!(
        best_mx_host(&dns, "null.test").await,
        Err(DnsError::NoMxHost { domain }) if domain == "null.test"
    ));
    assert_eq!(
        best_mx_host(&dns, "mixed.test").await.unwrap(),
        "mx.mixed.test"
    );
}

#[tokio::test]
async fn an_unknown_domain_has_no_mx_host() {
    let dns = FakeMxResolver::new();
    let error = best_mx_host(&dns, "nothing.invalid").await.unwrap_err();
    assert!(matches!(error, DnsError::NoMxHost { .. }), "{error:?}");
}
