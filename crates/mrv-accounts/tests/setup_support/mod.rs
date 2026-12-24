//! What `setup_flow.rs` runs on: a wiremock ISPDB that knows `flow.test`,
//! fake servers reached through a `MapDialer`, a temporary database, the
//! in-memory keychain and an event recorder.

use std::sync::{Arc, Mutex};

use mrv_accounts::{
    AccountEvents, AccountService, AccountSetup, Autoconfig, AutoconfigOptions, CredentialStore,
    GuessOptions, MemoryStore, Secret, SetupEnv,
};
use mrv_net::testing::{FakeMxResolver, MapDialer, MockSite};
use mrv_store::Store;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_smtp::FakeSmtp;
use mrv_testkit::{Credentials, FakeServer};
use mrv_types::{SetupId, SetupStage};
use wiremock::matchers::path;
use wiremock::{Mock, ResponseTemplate};

const DOMAINS: [&str; 4] = ["flow.test", "guess.test", "cert.test", "nothing.test"];

const FLOW_XML: &str = r#"<clientConfig version="1.1"><emailProvider id="flow.test">
  <domain>flow.test</domain><displayName>Flow</displayName>
  <incomingServer type="imap"><hostname>imap.flow.test</hostname><port>143</port>
    <socketType>plain</socketType><authentication>password-cleartext</authentication>
    <username>%EMAILADDRESS%</username></incomingServer>
  <outgoingServer type="smtp"><hostname>smtp.flow.test</hostname><port>587</port>
    <socketType>plain</socketType><authentication>password-cleartext</authentication>
    <username>%EMAILADDRESS%</username></outgoingServer>
</emailProvider></clientConfig>"#;

#[derive(Default)]
pub struct Recorder(Mutex<Vec<(SetupId, SetupStage)>>);

impl AccountEvents for Recorder {
    fn accounts_changed(&self) {}

    fn account_needs_auth(&self, _account: mrv_types::AccountId) {}

    fn setup_progress(&self, setup_id: SetupId, stage: SetupStage) {
        self.0.lock().unwrap().push((setup_id, stage));
    }
}

impl Recorder {
    pub fn stages(&self, id: SetupId) -> Vec<SetupStage> {
        let events = self.0.lock().unwrap();
        let stages = events.iter().filter(|(setup, _)| *setup == id);
        stages.map(|(_, stage)| stage.clone()).collect()
    }

    pub fn last(&self, id: SetupId) -> SetupStage {
        self.stages(id).pop().unwrap()
    }
}

pub struct Harness {
    pub setup: Arc<AccountSetup<MapDialer, FakeMxResolver>>,
    pub store: Arc<Store>,
    pub keychain: Arc<MemoryStore>,
    pub events: Arc<Recorder>,
    _site: MockSite,
    _servers: Vec<FakeServer>,
    _dir: tempfile::TempDir,
}

/// A site that answers for every test domain, with an ISPDB that knows
/// `flow.test` only.
async fn ispdb() -> (MockSite, Autoconfig<FakeMxResolver>) {
    let mut hosts: Vec<String> = vec!["ispdb.test".into()];
    for domain in DOMAINS {
        hosts.extend([format!("autoconfig.{domain}"), domain.to_owned()]);
    }
    let hosts: Vec<&str> = hosts.iter().map(String::as_str).collect();
    let site = MockSite::start_split(&[], &hosts).await.unwrap();
    Mock::given(path("/v1.1/flow.test"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(FLOW_XML, "text/xml"))
        .mount(site.server())
        .await;
    let options = AutoconfigOptions {
        ispdb_url: "http://ispdb.test/v1.1/{{domain}}".into(),
        ..AutoconfigOptions::default()
    };
    let cx = Autoconfig::new(site.client().unwrap(), FakeMxResolver::new(), options);
    (site, cx)
}

pub async fn harness(dialer: MapDialer, servers: Vec<FakeServer>) -> Harness {
    harness_with(dialer, servers, None).await
}

/// As [`harness`], with `OAuth2` sign-in turned on.
pub async fn harness_with(
    dialer: MapDialer,
    servers: Vec<FakeServer>,
    oauth: Option<mrv_accounts::OAuthContext>,
) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let keychain = Arc::new(MemoryStore::new());
    let events = Arc::new(Recorder::default());
    let accounts = AccountService::new(
        Arc::clone(&store),
        Arc::clone(&keychain) as Arc<dyn CredentialStore>,
        Arc::clone(&events) as Arc<dyn AccountEvents>,
    );
    let accounts = match oauth {
        Some(context) => accounts.with_oauth(context),
        None => accounts,
    };
    let (site, autoconfig) = ispdb().await;
    let env = SetupEnv {
        autoconfig,
        dialer,
        guess: GuessOptions::default(),
    };
    Harness {
        setup: AccountSetup::new(accounts, env),
        store,
        keychain,
        events,
        _site: site,
        _servers: servers,
        _dir: dir,
    }
}

pub fn alice(domain: &str) -> Credentials {
    Credentials {
        username: format!("alice@{domain}"),
        password: "password".into(),
    }
}

/// Plain fakes for `domain` at `imap_host:143` and `smtp_host:587`.
pub async fn plain_fakes(domain: &str, imap_host: &str, smtp_host: &str) -> Harness {
    let imap = FakeImap {
        accepted: alice(domain),
        ..FakeImap::default()
    };
    let smtp = FakeSmtp {
        accepted: alice(domain),
        ..FakeSmtp::default()
    };
    let (imap, smtp) = (imap.start().await.unwrap(), smtp.start().await.unwrap());
    let dialer =
        MapDialer::new()
            .route(imap_host, 143, imap.addr())
            .route(smtp_host, 587, smtp.addr());
    harness(dialer, vec![imap, smtp]).await
}

pub fn password(text: &str) -> Secret {
    Secret::new(text.into())
}
