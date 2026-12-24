use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::Namespace as NamespaceExtension;
use mrv_testkit::fake_imap::model::{FakeDaemon, FakeNamespace, NamespaceKind as FakeKind};
use mrv_types::{FolderFlags, RemoteFolder};

use super::{RoleChoices, assign_special_roles};
use crate::folders::discovery_tests::session;
use crate::{NamespaceList, build_folder_tree};

fn folder(path: &str, flags: FolderFlags) -> RemoteFolder {
    let flags = flags | FolderFlags::MAIL | FolderFlags::IMAP_BOX;
    RemoteFolder {
        remote_path: path.into(),
        name: path.into(),
        parent_path: None,
        delimiter: Some('/'),
        flags,
        subscribed: true,
    }
}

fn with_role(folders: &[RemoteFolder], role: FolderFlags) -> Vec<&str> {
    folders
        .iter()
        .filter(|f| f.flags.contains(role))
        .map(|f| f.remote_path.as_str())
        .collect()
}

// After test_mailboxes.js: `TRASH` is Trash, matched without case.
#[test]
fn roles_come_from_names_when_no_attribute_gives_them() {
    let mut folders = vec![
        folder("TRASH", FolderFlags::empty()),
        folder("Sent Items", FolderFlags::empty()),
        folder("Junk E-mail", FolderFlags::empty()),
    ];
    assign_special_roles(
        &mut folders,
        &NamespaceList::single_personal(Some('/')),
        &RoleChoices::default(),
    );
    assert_eq!(with_role(&folders, FolderFlags::TRASH), ["TRASH"]);
    assert_eq!(with_role(&folders, FolderFlags::SENT_MAIL), ["Sent Items"]);
    assert_eq!(with_role(&folders, FolderFlags::JUNK), ["Junk E-mail"]);
}

#[test]
fn an_attribute_beats_a_name_and_trash_goes_to_one_folder() {
    let mut folders = vec![
        folder("Trash", FolderFlags::empty()),
        folder("Bin", FolderFlags::TRASH),
        folder("Papierkorb", FolderFlags::TRASH),
        folder("Archives", FolderFlags::ARCHIVE),
        folder("All Mail", FolderFlags::ARCHIVE | FolderFlags::ALL_MAIL),
    ];
    assign_special_roles(
        &mut folders,
        &NamespaceList::single_personal(Some('/')),
        &RoleChoices::default(),
    );
    assert_eq!(with_role(&folders, FolderFlags::TRASH), ["Bin"]);
    // test_folderNamesImap.js: both keep Archive.
    assert_eq!(
        with_role(&folders, FolderFlags::ARCHIVE),
        ["Archives", "All Mail"]
    );
}

#[test]
fn folders_chosen_in_the_copies_settings_win() {
    let mut folders = vec![
        folder("Sent", FolderFlags::SENT_MAIL),
        folder("Outgoing", FolderFlags::empty()),
    ];
    let choices = RoleChoices {
        chosen: vec![(FolderFlags::SENT_MAIL, "Outgoing".into())],
    };
    assign_special_roles(
        &mut folders,
        &NamespaceList::single_personal(Some('/')),
        &choices,
    );
    assert_eq!(with_role(&folders, FolderFlags::SENT_MAIL), ["Outgoing"]);
}

/// `test_imapTrashDiscovery.js`: personal namespace `INBOX.`, delimiter `.`.
fn trash_server(with_trash: bool, special_use: bool) -> FakeImap {
    let options = FakeImap::default().extension(NamespaceExtension);
    {
        let mut account = options.daemon.lock().unwrap();
        *account = FakeDaemon::new('.');
        account.namespaces = vec![FakeNamespace::new("INBOX.", '.', FakeKind::Personal)];
        for name in ["INBOX.Other", "INBOX.Other.Trash", "INBOX.Trashcan"] {
            account.create_mailbox(name).unwrap().subscribed = true;
        }
        if with_trash {
            let trash = account.create_mailbox("INBOX.Trash").unwrap();
            trash.subscribed = true;
            if special_use {
                trash.add_attribute("\\Trash");
            }
        }
    }
    options
}

/// Two discoveries on one connection, as two refreshes: the paths with the
/// Trash role after each, and the CREATEs sent.
async fn discover_twice(options: FakeImap) -> (Vec<Vec<String>>, Vec<String>) {
    let transcript = options.transcript.clone();
    let (_server, mut conn, plan) = session(options).await;
    let mut trash_each_time = Vec::new();
    for _ in 0..2 {
        let mailboxes = conn.list_mailboxes(&plan).await.unwrap();
        let mut folders = build_folder_tree(mailboxes, &plan.namespaces);
        assign_special_roles(&mut folders, &plan.namespaces, &RoleChoices::default());
        conn.ensure_trash(&mut folders, &plan.namespaces, true)
            .await
            .unwrap();
        trash_each_time.push(
            with_role(&folders, FolderFlags::TRASH)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        );
    }
    let creates = transcript
        .lines()
        .into_iter()
        .filter(|l| l.starts_with("C: ") && l.contains(" CREATE "))
        .collect();
    (trash_each_time, creates)
}

// Ported from test_imapTrashDiscovery.js.
#[tokio::test]
async fn an_existing_trash_is_found_by_name_or_attribute() {
    for special_use in [false, true] {
        let (trash, creates) = discover_twice(trash_server(true, special_use)).await;
        assert_eq!(
            trash,
            [vec!["INBOX.Trash"], vec!["INBOX.Trash"]],
            "special use: {special_use}"
        );
        assert_eq!(creates, Vec::<String>::new());
    }
}

#[tokio::test]
async fn a_missing_trash_is_created_once() {
    let (trash, creates) = discover_twice(trash_server(false, false)).await;
    assert_eq!(trash, [vec!["INBOX.Trash"], vec!["INBOX.Trash"]]);
    assert_eq!(creates.len(), 1, "{creates:?}");
    assert!(creates[0].ends_with("CREATE INBOX.Trash"), "{creates:?}");
}

#[tokio::test]
async fn trash_is_left_alone_unless_deleting_moves_there() {
    let (_server, mut conn, plan) = session(trash_server(false, false)).await;
    let mut folders = Vec::new();
    conn.ensure_trash(&mut folders, &plan.namespaces, false)
        .await
        .unwrap();
    assert_eq!(folders, Vec::new());
}
