use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::Namespace as NamespaceExtension;
use mrv_testkit::fake_imap::model::{FakeNamespace, NamespaceKind as FakeKind};
use mrv_types::{AuthMethod, Security};

use super::{Namespace, NamespaceKind, NamespaceList};
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, Login};

fn list(entries: &[(NamespaceKind, &str)]) -> NamespaceList {
    NamespaceList::from_entries(
        entries
            .iter()
            .map(|(kind, prefix)| Namespace::new(*kind, prefix, Some('/')))
            .collect(),
    )
}

fn kind_of<'a>(namespaces: &'a NamespaceList, name: &str) -> Option<&'a str> {
    namespaces.for_mailbox(name).map(|n| n.raw_prefix.as_str())
}

// Ported from test_imapNamespaceRootMailbox.js: `shared` belongs to
// `shared/`, everything else to the personal "".
#[test]
fn a_namespace_root_belongs_to_the_namespace() {
    let namespaces = list(&[
        (NamespaceKind::Personal, ""),
        (NamespaceKind::Shared, "shared/"),
    ]);
    assert_eq!(kind_of(&namespaces, "shared"), Some("shared/"));
    assert_eq!(kind_of(&namespaces, "shared/sub"), Some("shared/"));
    assert_eq!(kind_of(&namespaces, "sha"), Some(""));
    assert_eq!(kind_of(&namespaces, "folder"), Some(""));
}

#[test]
fn the_longest_prefix_wins_and_inbox_is_personal() {
    let namespaces = list(&[
        (NamespaceKind::Personal, "INBOX/"),
        (NamespaceKind::Shared, "Public/"),
        (NamespaceKind::Shared, "Public/Users/"),
    ]);
    assert_eq!(
        kind_of(&namespaces, "Public/Users/ann"),
        Some("Public/Users/")
    );
    assert_eq!(kind_of(&namespaces, "Public/notes"), Some("Public/"));
    assert_eq!(kind_of(&namespaces, "inbox"), Some("INBOX/"));
    assert_eq!(kind_of(&namespaces, "Elsewhere"), None);
}

#[test]
fn a_tie_goes_to_the_namespace_listed_later() {
    let namespaces = list(&[(NamespaceKind::Personal, ""), (NamespaceKind::Shared, "")]);
    assert_eq!(
        namespaces.for_mailbox("x").map(|n| n.kind),
        Some(NamespaceKind::Shared)
    );
}

async fn namespaces_from(fake: Vec<FakeNamespace>) -> Option<NamespaceList> {
    let options = FakeImap::default().extension(NamespaceExtension);
    options.daemon.lock().unwrap().namespaces = fake;
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    conn.authenticate(&login).await.unwrap();
    conn.after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap()
        .namespaces
}

// Ported from test_imapNamespaceComma.js: a comma inside a prefix survives
// (the stored form is JSON from 8.6 on, which has no such pitfall).
#[tokio::test]
async fn prefixes_with_commas_and_utf7_come_through_intact() {
    let namespaces = namespaces_from(vec![
        FakeNamespace::new("x,", '/', FakeKind::Personal),
        FakeNamespace::new("a,", '/', FakeKind::Shared),
        FakeNamespace::new("Öffentlich/", '/', FakeKind::Shared),
    ])
    .await
    .unwrap();
    let prefixes: Vec<(NamespaceKind, &str, &str)> = namespaces
        .entries()
        .iter()
        .map(|n| (n.kind, n.prefix.as_str(), n.raw_prefix.as_str()))
        .collect();
    assert_eq!(
        prefixes,
        [
            (NamespaceKind::Personal, "x,", "x,"),
            (NamespaceKind::Shared, "a,", "a,"),
            (NamespaceKind::Shared, "Öffentlich/", "&ANY-ffentlich/"),
        ]
    );
}

#[test]
fn without_namespace_there_is_one_personal_namespace() {
    let namespaces = NamespaceList::single_personal(Some('.'));
    assert_eq!(
        namespaces.default_personal().map(|n| n.delimiter),
        Some(Some('.'))
    );
    assert_eq!(kind_of(&namespaces, "anything"), Some(""));
}
