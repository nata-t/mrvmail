use std::time::{Duration, Instant};

use mrv_net::testing::{FakeMxResolver, MockSite};
use mrv_types::Protocol;
use wiremock::matchers::{header, path};
use wiremock::{Mock, ResponseTemplate};

use super::*;
use crate::autoconfig::AutoconfigOptions;
use crate::model::ConfigSource;

const ISPDB: &str = "http://ispdb.test/v1.1/{{domain}}";

fn xml(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "text/xml")
}

/// A mock for `domain`: its autoconfig host and the domain itself over http
/// only, and an ISPDB at `ispdb.test`. MX lookups find nothing.
async fn site_for(domain: &str) -> (MockSite, Autoconfig<FakeMxResolver>) {
    let autoconfig = format!("autoconfig.{domain}");
    let site = MockSite::start_split(&[], &[&autoconfig, domain, "ispdb.test"])
        .await
        .unwrap();
    let options = AutoconfigOptions {
        ispdb_url: ISPDB.into(),
        ..AutoconfigOptions::default()
    };
    let cx = Autoconfig::new(site.client().unwrap(), FakeMxResolver::new(), options);
    (site, cx)
}

// Ported from test_findConfig.js testFindConfigFound
#[tokio::test]
async fn test_find_config_found() {
    let (site, cx) = site_for("imap.test").await;
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("basic.imap.test.xml")))
        .mount(site.server())
        .await;
    let start = Instant::now();
    let config = discover(&cx, "yamatoo.nadeshiko@imap.test", &CancelToken::new())
        .await
        .unwrap()
        .unwrap();
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(config.incoming.protocol, Protocol::Imap);
    assert_eq!(config.outgoing.protocol, Protocol::Smtp);
    assert_eq!(config.incoming_alternatives.len(), 0);
}

// Ported from test_findConfig.js testFindConfigNotFound
#[tokio::test]
async fn test_find_config_not_found() {
    let (site, cx) = site_for("imap.testtt").await;
    // Only the other domain has a file, as in Thunderbird's test.
    Mock::given(path("/mail/config-v1.1.xml"))
        .and(header("host", "autoconfig.imap.test"))
        .respond_with(xml(fixture!("basic.imap.test.xml")))
        .mount(site.server())
        .await;
    let found = discover(&cx, "yamatoo.nadeshiko@imap.testtt", &CancelToken::new())
        .await
        .unwrap();
    assert_eq!(found, None);
}

// Ported from test_findConfig.js test_findConfigAbort
#[tokio::test]
async fn test_find_config_abort() {
    let (site, cx) = site_for("imap.test").await;
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("basic.imap.test.xml")))
        .mount(site.server())
        .await;
    let cancel = CancelToken::new();
    cancel.cancel();
    let found = discover(&cx, "yamatoo.nadeshiko@imap.test", &cancel).await;
    assert_eq!(found.unwrap(), None);
    assert_eq!(site.server().received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn cancelling_a_running_search_returns_at_once() {
    let (site, cx) = site_for("imap.test").await;
    let slow = xml(fixture!("basic.imap.test.xml")).set_delay(Duration::from_secs(4));
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(slow)
        .mount(site.server())
        .await;
    let cancel = CancelToken::new();
    let stopper = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        stopper.cancel();
    });
    let start = Instant::now();
    let found = discover(&cx, "yamatoo.nadeshiko@imap.test", &cancel).await;
    assert_eq!(found.unwrap(), None);
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "{:?}",
        start.elapsed()
    );
}

#[tokio::test]
async fn the_provider_wins_over_the_ispdb() {
    let (site, cx) = site_for("imap.test").await;
    Mock::given(path("/v1.1/imap.test"))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    let email = "yamatoo.nadeshiko@imap.test";
    let config = discover(&cx, email, &CancelToken::new()).await.unwrap();
    assert_eq!(config.unwrap().source, ConfigSource::Ispdb);

    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("basic.imap.test.xml")))
        .mount(site.server())
        .await;
    let config = discover(&cx, email, &CancelToken::new()).await.unwrap();
    assert_eq!(config.unwrap().source, ConfigSource::Isp { https: false });
}

#[tokio::test]
async fn a_bad_address_is_an_error() {
    let (_site, cx) = site_for("imap.test").await;
    for bad in ["no-at-sign", "@imap.test", "a@b@c", "a@not a host"] {
        let error = discover(&cx, bad, &CancelToken::new()).await.unwrap_err();
        assert!(
            matches!(error, AutoconfigError::InvalidAddress(_)),
            "{bad}: {error:?}"
        );
    }
}
