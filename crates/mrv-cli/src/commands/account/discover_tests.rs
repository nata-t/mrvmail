use mrv_net::testing::{FakeMxResolver, MockSite};
use wiremock::matchers::path;
use wiremock::{Mock, ResponseTemplate};

use super::*;

const BASIC_IMAP: &str =
    include_str!("../../../../mrv-testkit/fixtures/autoconfig/basic.imap.test.xml");

/// `imap.test` and an ISPDB at `ispdb.test`, all on the mock; MX finds
/// nothing. Nothing reaches the network.
async fn mock() -> (MockSite, Autoconfig<FakeMxResolver>) {
    let site = MockSite::start_split(&[], &["autoconfig.imap.test", "imap.test", "ispdb.test"])
        .await
        .unwrap();
    let options = options(Some("http://ispdb.test/v1.1/".into()));
    let cx = Autoconfig::new(site.client().unwrap(), FakeMxResolver::new(), options);
    (site, cx)
}

async fn serve_ispdb_entry(site: &MockSite) {
    Mock::given(path("/v1.1/imap.test"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(BASIC_IMAP, "text/xml"))
        .mount(site.server())
        .await;
}

#[tokio::test]
async fn discover_prints_the_servers_found() {
    let (site, cx) = mock().await;
    serve_ispdb_entry(&site).await;
    let text = report(&cx, "ann@imap.test", false, &CancelToken::new())
        .await
        .unwrap();
    assert_eq!(
        text,
        "imap.test (from Thunderbird's ISPDB)\n\
         incoming  imap mail.imap.test:993  tls  password  user %EMAILLOCALPART%\n\
         outgoing  smtp mail.imap.test:465  tls  password  user %EMAILLOCALPART%\n"
    );
}

#[tokio::test]
async fn discover_json_prints_the_config() {
    let (site, cx) = mock().await;
    serve_ispdb_entry(&site).await;
    let text = report(&cx, "ann@imap.test", true, &CancelToken::new())
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["incoming"]["host"], "mail.imap.test");
    assert_eq!(json["source"]["kind"], "ispdb");
}

#[tokio::test]
async fn discover_says_when_nothing_is_found() {
    let (_site, cx) = mock().await;
    let cancel = CancelToken::new();
    let text = report(&cx, "ann@imap.test", false, &cancel).await.unwrap();
    assert_eq!(text, "no settings found for ann@imap.test\n");
    let json = report(&cx, "ann@imap.test", true, &cancel).await.unwrap();
    assert_eq!(json, "null\n");
}

#[test]
fn discover_ispdb_url_replaces_the_default() {
    assert_eq!(options(None).ispdb_url, DEFAULT_ISPDB_URL);
    assert_eq!(
        options(Some("http://localhost:9/{{domain}}".into())).ispdb_url,
        "http://localhost:9/{{domain}}"
    );
}
