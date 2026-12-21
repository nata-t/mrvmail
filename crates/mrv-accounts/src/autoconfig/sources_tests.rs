use mrv_net::testing::{FakeMxResolver, MockSite};
use mrv_types::Security;
use wiremock::matchers::{headers, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use super::*;
use crate::autoconfig::AutoconfigOptions;
use crate::model::{PlaceholderValues, replace_placeholders};

const EMAIL: &str = "yamato.nadeshiko@test.test";

const ISP: IspOptions = IspOptions {
    https_only: false,
    use_well_known: true,
};

fn xml(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "text/xml")
}

fn cx(site: &MockSite, options: AutoconfigOptions) -> Autoconfig<FakeMxResolver> {
    Autoconfig::new(site.client().unwrap(), FakeMxResolver::new(), options)
}

/// `AccountConfig.replaceVariables(config, "Yamato Nadeshiko", EMAIL)`.
fn filled(mut config: AccountConfig) -> AccountConfig {
    let values = PlaceholderValues {
        real_name: "Yamato Nadeshiko".into(),
        email: EMAIL.into(),
    };
    replace_placeholders(&mut config, &values).unwrap();
    config
}

// Ported from test_fetchConfig.js testFetchConfigFromISP, first half: the
// file at http://autoconfig.test.test/mail/config-v1.1.xml.
#[tokio::test]
async fn test_fetch_config_from_isp() {
    let site = MockSite::start_split(&[], &["autoconfig.test.test", "test.test"])
        .await
        .unwrap();
    Mock::given(path("/mail/config-v1.1.xml"))
        .and(query_param("emailaddress", EMAIL))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    let config = from_isp(
        &cx(&site, AutoconfigOptions::default()),
        "test.test",
        EMAIL,
        ISP,
    )
    .await
    .unwrap();
    let config = filled(config);
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "mail.test.test");
    assert_eq!(config.incoming.security, Security::Tls);
    assert_eq!(config.outgoing.username, "yamato.nadeshiko");
    assert_eq!(config.outgoing.host, "mail.test.test");
    assert_eq!(config.outgoing.security, Security::Tls);
    assert_eq!(config.identity.real_name, "Yamato Nadeshiko");
    assert_eq!(config.identity.email, EMAIL);
    assert_eq!(config.source, ConfigSource::Isp { https: false });
}

// Ported from test_fetchConfig.js testFetchConfigFromISP, second half: the
// file at http://test.test/.well-known/autoconfig/mail/config-v1.1.xml
// (`pop.test.test.xml` with an IMAP server, see the fixtures README).
#[tokio::test]
async fn test_fetch_config_from_isp_well_known() {
    let site = MockSite::start_split(&[], &["autoconfig.test.test", "test.test"])
        .await
        .unwrap();
    Mock::given(path("/.well-known/autoconfig/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("starttls.test.test.xml")))
        .mount(site.server())
        .await;
    let config = from_isp(
        &cx(&site, AutoconfigOptions::default()),
        "test.test",
        EMAIL,
        ISP,
    )
    .await
    .unwrap();
    let config = filled(config);
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "imap.test.test");
    assert_eq!(config.incoming.security, Security::StartTls);
    assert_eq!(config.outgoing.username, EMAIL);
    assert_eq!(config.outgoing.host, "smtp.test.test");
    assert_eq!(config.outgoing.security, Security::StartTls);
    assert_eq!(config.source, ConfigSource::Isp { https: false });
}

#[tokio::test]
async fn https_wins_over_http_and_the_address_can_stay_home() {
    let site = MockSite::start(&["autoconfig.test.test", "test.test"])
        .await
        .unwrap();
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    let options = AutoconfigOptions {
        send_email_address: false,
        ..AutoconfigOptions::default()
    };
    let config = from_isp(&cx(&site, options), "test.test", EMAIL, ISP)
        .await
        .unwrap();
    assert_eq!(config.source, ConfigSource::Isp { https: true });
    let requests = site.server().received_requests().await.unwrap();
    assert!(requests.iter().all(|request| request.url.query().is_none()));
}

#[tokio::test]
async fn https_only_never_asks_over_http() {
    let site = MockSite::start_split(&[], &["autoconfig.test.test", "test.test"])
        .await
        .unwrap();
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    let https_only = IspOptions {
        https_only: true,
        ..ISP
    };
    let cx = cx(&site, AutoconfigOptions::default());
    let error = from_isp(&cx, "test.test", EMAIL, https_only)
        .await
        .unwrap_err();
    assert!(
        matches!(&error, AutoconfigError::NotFound(errors) if errors.len() == 2),
        "{error:?}"
    );
    assert_eq!(site.server().received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn a_broken_file_falls_through_to_the_next_url() {
    let site = MockSite::start(&["autoconfig.test.test", "test.test"])
        .await
        .unwrap();
    Mock::given(path("/mail/config-v1.1.xml"))
        .respond_with(xml("<html>parked domain</html>"))
        .mount(site.server())
        .await;
    Mock::given(path("/.well-known/autoconfig/mail/config-v1.1.xml"))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    let cx = cx(&site, AutoconfigOptions::default());
    let config = from_isp(&cx, "test.test", EMAIL, ISP).await.unwrap();
    assert_eq!(config.incoming.host, "mail.test.test");
}

// Ported from test_fetchConfig.js testFetchConfigFromDB
#[tokio::test]
async fn test_fetch_config_from_db() {
    let site = MockSite::start_split(&[], &["autoconfig.server"])
        .await
        .unwrap();
    Mock::given(path("/autoconfig/1/test.test"))
        .and(headers(
            "Accept",
            vec!["application/xml", "text/xml", "*/*"],
        ))
        .respond_with(xml(fixture!("imap.test.test.xml")))
        .mount(site.server())
        .await;
    Mock::given(path("/autoconfig/2/test.test.xml"))
        .respond_with(xml(fixture!("starttls.test.test.xml")))
        .mount(site.server())
        .await;
    let appended = AutoconfigOptions {
        ispdb_url: "http://autoconfig.server/autoconfig/1/".into(),
        ..AutoconfigOptions::default()
    };
    let config = filled(from_ispdb(&cx(&site, appended), "test.test").await.unwrap());
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "mail.test.test");
    assert_eq!(config.outgoing.security, Security::Tls);
    assert_eq!(config.source, ConfigSource::Ispdb);

    let pattern = AutoconfigOptions {
        ispdb_url: "http://autoconfig.server/autoconfig/2/{{domain}}.xml".into(),
        ..AutoconfigOptions::default()
    };
    let config = filled(from_ispdb(&cx(&site, pattern), "test.test").await.unwrap());
    assert_eq!(config.incoming.host, "imap.test.test");
    assert_eq!(config.incoming.security, Security::StartTls);
    assert_eq!(config.outgoing.username, EMAIL);
    assert_eq!(config.outgoing.host, "smtp.test.test");
    assert_eq!(config.source, ConfigSource::Ispdb);
    let requests = site.server().received_requests().await.unwrap();
    assert!(requests.iter().all(|request| request.url.query().is_none()));
}

#[tokio::test]
async fn the_ispdb_can_be_turned_off() {
    let site = MockSite::start(&["live.thunderbird.net"]).await.unwrap();
    let off = AutoconfigOptions {
        use_ispdb: false,
        ..AutoconfigOptions::default()
    };
    let error = from_ispdb(&cx(&site, off), "test.test").await.unwrap_err();
    assert!(matches!(error, AutoconfigError::IspdbDisabled), "{error:?}");
    assert_eq!(site.server().received_requests().await.unwrap().len(), 0);
}
