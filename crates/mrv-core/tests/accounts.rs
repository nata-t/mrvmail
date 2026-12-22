//! Accounts through the core: create, list, and the change event.
#![allow(clippy::unwrap_used)]

use mrv_accounts::{
    AccountConfig, AccountsError, ConfigSource, IdentityDraft, NewAccount, ServerConfig,
};
use mrv_core::{Core, CoreError, CoreEvent};
use mrv_testkit::TempDataDir;
use mrv_types::{AccountKind, AuthMethod, Protocol, Security, SetupId};

fn server(protocol: Protocol, host: &str, port: u16) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: "bo@example.org".into(),
    }
}

fn config() -> AccountConfig {
    AccountConfig {
        incoming: server(Protocol::Imap, "imap.example.org", 993),
        incoming_alternatives: vec![],
        outgoing: server(Protocol::Smtp, "smtp.example.org", 465),
        outgoing_alternatives: vec![],
        identity: IdentityDraft {
            real_name: "Bo".into(),
            email: "bo@example.org".into(),
        },
        source: ConfigSource::User,
        display_name: "example.org".into(),
        domains: vec!["example.org".into()],
    }
}

#[tokio::test]
async fn a_created_account_is_listed_and_announced() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mut events = core.events().subscribe();
    let id = core
        .accounts()
        .create_account(NewAccount { config: config() })
        .await
        .unwrap();
    let listed = core.accounts().list_accounts().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].id, listed[0].kind), (id, AccountKind::Imap));
    assert_eq!(listed[0].display_name, "bo@example.org");
    assert_eq!(events.try_recv().unwrap(), CoreEvent::AccountsChanged);
}

#[tokio::test]
async fn accounts_survive_a_restart() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    core.accounts()
        .create_account(NewAccount { config: config() })
        .await
        .unwrap();
    core.shutdown().unwrap();
    let again = Core::open(dir.config()).unwrap();
    assert_eq!(again.accounts().list_accounts().await.unwrap().len(), 1);
}

#[tokio::test]
async fn account_errors_convert_into_core_errors() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mut config = config();
    config.incoming.host.clear();
    let error = core
        .accounts()
        .create_account(NewAccount { config })
        .await
        .map_err(CoreError::from)
        .unwrap_err();
    assert!(matches!(error, CoreError::Accounts(_)));
}

#[tokio::test]
async fn the_core_exposes_the_account_setup() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let setup = core.account_setup();
    assert!(matches!(
        setup.start_setup("not an address", "Bo"),
        Err(AccountsError::InvalidAddress(_))
    ));
    assert!(matches!(
        setup.cancel_setup(SetupId(42)),
        Err(AccountsError::UnknownSetup(SetupId(42)))
    ));
    core.shutdown().unwrap();
}
