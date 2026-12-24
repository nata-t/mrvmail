use imap_codec::ResponseCodec;
use imap_codec::decode::Decoder;
use imap_next::imap_types::response::{Data, Response};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::fake_imap::extensions::{Id, ListExtended, Namespace as NamespaceExtension};
use mrv_testkit::fake_imap::model::{FakeMailbox, FakeNamespace, NamespaceKind as FakeKind};
use mrv_testkit::fake_imap::{FakeImap, Transcript};
use mrv_types::{AuthMethod, Security};

use super::{ListPlan, NamespaceList, RemoteMailbox};
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, Login};

/// Signs in, sets up and lists, as a folder refresh will.
async fn listed(options: FakeImap) -> (Vec<RemoteMailbox>, Transcript) {
    let transcript = options.transcript.clone();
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
    let info = conn
        .after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    let namespaces = match info.namespaces {
        Some(namespaces) => namespaces,
        None => NamespaceList::single_personal(conn.hierarchy_delimiter().await.unwrap()),
    };
    let plan = ListPlan {
        namespaces,
        server_id: info.server_id,
    };
    (conn.list_mailboxes(&plan).await.unwrap(), transcript)
}

/// The mailboxes of `test_listSubscribed.js` and `test_lsub.js`.
fn subscription_server(options: FakeImap) -> FakeImap {
    {
        let mut account = options.daemon.lock().unwrap();
        account.mailbox_mut("INBOX").unwrap().subscribed = true;
        let folder1 = account.create_mailbox("folder1").unwrap();
        folder1.subscribed = true;
        folder1.add_attribute("\\Noselect");
        let folder11 = account.create_mailbox("folder1/folder11").unwrap();
        folder11.subscribed = true;
        folder11.add_attribute("\\Noinferiors");
        let mut folder2 = FakeMailbox::new("folder2", 50);
        folder2.add_attribute("\\NonExistent");
        folder2.subscribed = true;
        account.insert(folder2);
        account.create_mailbox("folder3").unwrap();
    }
    options
}

fn find<'a>(mailboxes: &'a [RemoteMailbox], name: &str) -> &'a RemoteMailbox {
    mailboxes
        .iter()
        .find(|m| m.name == name)
        .unwrap_or_else(|| panic!("no {name} in {mailboxes:?}"))
}

/// folder2 is kept as a Noselect folder; folder3 is listed, unsubscribed
/// (Thunderbird hides it; mrvmail keeps it for "Show unsubscribed folders").
fn assert_subscription_tree(mailboxes: &[RemoteMailbox]) {
    let folder1 = find(mailboxes, "folder1");
    assert!(folder1.has("\\Noselect") && !folder1.has("\\Noinferiors") && folder1.subscribed);
    let folder11 = find(mailboxes, "folder1/folder11");
    assert!(folder11.has("\\Noinferiors") && !folder11.has("\\Noselect"));
    let folder2 = find(mailboxes, "folder2");
    assert!(folder2.has("\\Noselect") && folder2.subscribed);
    assert!(!find(mailboxes, "folder3").subscribed);
    assert!(find(mailboxes, "INBOX").subscribed);
}

// Ported from test_listSubscribed.js (`* ID NIL`).
#[tokio::test]
async fn list_extended_returns_subscriptions_and_lsub_the_ghosts() {
    let options = subscription_server(
        FakeImap::default()
            .extension(ListExtended::default())
            .extension(Id::new("NIL")),
    );
    let (mailboxes, transcript) = listed(options).await;
    assert_subscription_tree(&mailboxes);
    assert!(
        transcript
            .lines()
            .iter()
            .any(|l| l.ends_with("LIST \"\" \"*\" RETURN (SUBSCRIBED)"))
    );
}

// Ported from test_listSubscribed.js, the Zimbra versions: broken ones get
// a plain LIST, and the result is the same.
#[tokio::test]
async fn broken_zimbra_gets_a_plain_list() {
    let id = Id::new("(\"NAME\" \"Zimbra\" \"VERSION\" \"7.2.2_GA_2790\")");
    let options = subscription_server(
        FakeImap::default()
            .extension(ListExtended::default())
            .extension(id),
    );
    let (mailboxes, transcript) = listed(options).await;
    assert_subscription_tree(&mailboxes);
    let lines = transcript.lines();
    assert!(
        lines.iter().any(|l| l.ends_with(" LIST \"\" \"*\"")),
        "{lines:#?}"
    );
    assert!(!lines.iter().any(|l| l.contains("RETURN")));
}

// Ported from test_lsub.js: no LIST-EXTENDED, so LIST plus LSUB.
#[tokio::test]
async fn without_list_extended_list_and_lsub_are_merged() {
    let (mailboxes, _) = listed(subscription_server(FakeImap::default())).await;
    assert_subscription_tree(&mailboxes);
}

// Ported from test_ignoreSubscription.js: every mailbox is listed.
#[tokio::test]
async fn every_mailbox_is_listed_whatever_its_subscription() {
    let options = FakeImap::default();
    {
        let mut account = options.daemon.lock().unwrap();
        account.create_mailbox("top1").unwrap();
        account.create_mailbox("top2").unwrap().subscribed = true;
        account.create_mailbox("INBOX/sf1").unwrap();
        account.create_mailbox("INBOX/sf2").unwrap().subscribed = true;
    }
    let (mailboxes, _) = listed(options).await;
    let names: Vec<(&str, bool)> = mailboxes
        .iter()
        .map(|m| (m.name.as_str(), m.subscribed))
        .collect();
    assert_eq!(
        names,
        [
            ("INBOX", false),
            ("INBOX/sf1", false),
            ("INBOX/sf2", true),
            ("top1", false),
            ("top2", true)
        ]
    );
}

// Ported from test_imapMailboxNameRoundTrip.js: every name once, decoded,
// with the raw name the server knows.
/// The mailboxes of `test_imapMailboxNameRoundTrip.js`, in three namespaces.
fn round_trip_server() -> FakeImap {
    let options = FakeImap::default().extension(NamespaceExtension);
    {
        let mut account = options.daemon.lock().unwrap();
        account.namespaces = vec![
            FakeNamespace::new("", '/', FakeKind::Personal),
            FakeNamespace::new("other/user/", '/', FakeKind::OtherUsers),
            FakeNamespace::new("shared/", '/', FakeKind::Shared),
        ];
        for name in [
            "shared",
            "shared/sub",
            "folder",
            "sha",
            "other",
            "other/user",
            "other/user/ann",
            "Entwürfe",
        ] {
            account.create_mailbox(name).unwrap();
        }
    }
    options
}

#[tokio::test]
async fn names_round_trip_across_namespaces() {
    let options = round_trip_server();
    let (mailboxes, transcript) = listed(options).await;
    let mut names: Vec<&str> = mailboxes.iter().map(|m| m.name.as_str()).collect();
    names.sort_unstable();
    let expected = [
        "Entwürfe",
        "INBOX",
        "folder",
        "other",
        "other/user",
        "other/user/ann",
        "sha",
        "shared",
        "shared/sub",
    ];
    assert_eq!(names, expected);
    assert_eq!(find(&mailboxes, "Entwürfe").raw_name, "Entw&APw-rfe");
    // The namespaces were listed by their own prefixes.
    assert!(
        transcript
            .lines()
            .iter()
            .any(|l| l.ends_with("LIST \"\" \"shared/*\""))
    );
}

fn decoded_list(line: &str) -> RemoteMailbox {
    let (_, response) = ResponseCodec::default().decode(line.as_bytes()).unwrap();
    let Response::Data(Data::List {
        items,
        delimiter,
        mailbox,
    }) = response
    else {
        panic!("not a LIST")
    };
    RemoteMailbox::from_reply(&items, delimiter.map(|d| d.inner()), &mailbox, false)
}

// PossibleImapMailbox: a trailing delimiter isn't part of the name.
#[test]
fn a_trailing_delimiter_is_dropped() {
    let mailbox = decoded_list("* LIST (\\HasChildren) \"/\" \"Projects/\"\r\n");
    assert_eq!(
        (mailbox.raw_name.as_str(), mailbox.name.as_str()),
        ("Projects", "Projects")
    );
    assert_eq!(decoded_list("* LIST () \".\" inbox\r\n").raw_name, "INBOX");
}
