use mrv_net::testing::{FakeMxResolver, MockSite};
use wiremock::matchers::path;
use wiremock::{Mock, ResponseTemplate};

use super::*;
use crate::autoconfig::AutoconfigOptions;
use crate::model::{PlaceholderValues, replace_placeholders};

const EMAIL: &str = "yamato.nadeshiko@example.com";

fn xml(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "text/xml")
}

fn ispdb_at(url: &str) -> AutoconfigOptions {
    AutoconfigOptions {
        ispdb_url: url.into(),
        ..AutoconfigOptions::default()
    }
}

fn filled(mut config: AccountConfig, email: &str) -> AccountConfig {
    let values = PlaceholderValues {
        real_name: "Yamato Nadeshiko".into(),
        email: email.into(),
    };
    replace_placeholders(&mut config, &values).unwrap();
    config
}

/// Every host `for_mx` may ask stays on the mock: the ISPDB over http, the
/// providers' autoconfig hosts without a certificate, so https to them fails.
async fn mx_site() -> MockSite {
    let hosts = [
        "autoconfig.server",
        "autoconfig.test.test",
        "autoconfig.subdomains.of.test.test",
    ];
    MockSite::start_split(&[], &hosts).await.unwrap()
}

// Ported from test_fetchConfig.js testFetchConfigForMX (`example.com.xml` and
// `pop.test.test.xml` with an IMAP server, see the fixtures README).
#[tokio::test]
async fn test_fetch_config_for_mx() {
    let site = mx_site().await;
    Mock::given(path("/autoconfig/2/test.test.xml"))
        .respond_with(xml(fixture!("imap.example.com.xml")))
        .mount(site.server())
        .await;
    let options = ispdb_at("http://autoconfig.server/autoconfig/2/{{domain}}.xml");
    let dns = FakeMxResolver::new().with("example.com", 0, "test.test");
    let cx = Autoconfig::new(site.client().unwrap(), dns, options.clone());
    let config = filled(for_mx(&cx, "example.com", EMAIL).await.unwrap(), EMAIL);
    assert_eq!(cx.dns.asked(), ["example.com"]);
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "imap.example.com");
    assert_eq!(config.outgoing.username, EMAIL);
    assert_eq!(config.outgoing.host, "smtp.example.com");
    assert_eq!(config.identity.real_name, "Yamato Nadeshiko");
    assert_eq!(config.source, ConfigSource::Mx);

    // The MX host's parent domain is asked first, and wins over the
    // registrable domain's entry that is still there.
    Mock::given(path("/autoconfig/2/subdomains.of.test.test.xml"))
        .respond_with(xml(fixture!("starttls.test.test.xml")))
        .mount(site.server())
        .await;
    let dns = FakeMxResolver::new().with("example.com", 0, "many.subdomains.of.test.test");
    let cx = Autoconfig::new(site.client().unwrap(), dns, options);
    let config = filled(for_mx(&cx, "example.com", EMAIL).await.unwrap(), EMAIL);
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "imap.test.test");
    assert_eq!(config.outgoing.username, EMAIL);
    assert_eq!(config.outgoing.host, "smtp.test.test");
}

// Ported from test_fetchConfig.js testFetchConfigFromProviderViaMX
#[tokio::test]
async fn test_fetch_config_from_provider_via_mx() {
    let site = MockSite::start(&["autoconfig.test.test", "alt.test.test"])
        .await
        .unwrap();
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("imap.example.com.xml")))
        .mount(site.server())
        .await;
    Mock::given(path("/test.test"))
        .respond_with(ResponseTemplate::new(404))
        .mount(site.server())
        .await;
    let dns = FakeMxResolver::new().with("domain.test", 0, "mx.test.test");
    let options = ispdb_at("https://alt.test.test/{{domain}}");
    let cx = Autoconfig::new(site.client().unwrap(), dns, options);
    let email = "user@domain.test";
    let config = for_mx(&cx, "domain.test", email).await.unwrap();
    let values = PlaceholderValues {
        real_name: "Full Name".into(),
        email: email.into(),
    };
    let mut config = config;
    replace_placeholders(&mut config, &values).unwrap();
    assert_eq!(cx.dns.asked(), ["domain.test"]);
    assert_eq!(config.incoming.username, "user");
    assert_eq!(config.incoming.host, "imap.example.com");
    assert_eq!(config.outgoing.username, email);
    assert_eq!(config.outgoing.host, "smtp.example.com");
    assert_eq!(config.identity.real_name, "Full Name");
    assert_eq!(config.source, ConfigSource::Mx);
    let requests = site.server().received_requests().await.unwrap();
    let mut paths: Vec<&str> = requests.iter().map(|request| request.url.path()).collect();
    paths.sort_unstable();
    assert_eq!(paths, ["/mail/config-v1.1.xml", "/test.test"]);
}

#[tokio::test]
async fn an_mx_host_in_the_same_domain_asks_nothing() {
    let site = mx_site().await;
    let dns = FakeMxResolver::new().with("example.com", 10, "mx.example.com");
    let cx = Autoconfig::new(site.client().unwrap(), dns, AutoconfigOptions::default());
    let error = for_mx(&cx, "example.com", EMAIL).await.unwrap_err();
    assert!(
        matches!(&error, AutoconfigError::MxSameDomain { domain } if domain == "example.com"),
        "{error:?}"
    );
    assert_eq!(site.server().received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn a_domain_without_mx_fails_with_the_dns_error() {
    let site = mx_site().await;
    let cx = Autoconfig::new(
        site.client().unwrap(),
        FakeMxResolver::new(),
        AutoconfigOptions::default(),
    );
    let error = for_mx(&cx, "example.com", EMAIL).await.unwrap_err();
    assert!(matches!(error, AutoconfigError::Dns(_)), "{error:?}");
}
