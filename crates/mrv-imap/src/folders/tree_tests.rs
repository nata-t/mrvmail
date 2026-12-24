use mrv_types::FolderFlags;

use super::build_folder_tree;
use crate::{NamespaceList, RemoteMailbox};

fn mailbox(
    raw_name: &str,
    name: &str,
    delimiter: Option<char>,
    attributes: &[&str],
) -> RemoteMailbox {
    let attributes = attributes.iter().map(|a| (*a).to_owned()).collect();
    RemoteMailbox {
        raw_name: raw_name.into(),
        name: name.into(),
        delimiter,
        attributes,
        subscribed: true,
    }
}

fn paths(folders: &[mrv_types::RemoteFolder]) -> Vec<(&str, &str, Option<&str>)> {
    folders
        .iter()
        .map(|f| {
            (
                f.remote_path.as_str(),
                f.name.as_str(),
                f.parent_path.as_deref(),
            )
        })
        .collect()
}

// After test_imapDeleteFolderDotDelimiter.js: `.` and a space in the leaf.
#[test]
fn names_split_on_the_delimiter() {
    let mailboxes = vec![
        mailbox("parent", "parent", Some('.'), &[]),
        mailbox("parent.my child", "parent.my child", Some('.'), &[]),
    ];
    let folders = build_folder_tree(mailboxes, &NamespaceList::single_personal(Some('.')));
    assert_eq!(
        paths(&folders),
        [
            ("parent", "parent", None),
            ("parent.my child", "my child", Some("parent"))
        ]
    );
}

#[test]
fn missing_levels_are_added_as_noselect() {
    let mailboxes = vec![mailbox("a/b/c", "a/b/c", Some('/'), &[])];
    let folders = build_folder_tree(mailboxes, &NamespaceList::single_personal(Some('/')));
    assert_eq!(
        paths(&folders),
        [
            ("a", "a", None),
            ("a/b", "b", Some("a")),
            ("a/b/c", "c", Some("a/b"))
        ]
    );
    assert!(folders[0].flags.contains(FolderFlags::IMAP_NOSELECT) && !folders[0].subscribed);
    assert!(!folders[2].flags.contains(FolderFlags::IMAP_NOSELECT));
}

#[test]
fn nonexistent_is_noselect_and_inbox_keeps_its_name() {
    let mailboxes = vec![
        mailbox("Inbox/Sub", "Inbox/Sub", Some('/'), &[]),
        mailbox("INBOX", "INBOX", Some('/'), &[]),
        mailbox("Gone", "Gone", Some('/'), &["\\NonExistent"]),
        mailbox("Leaf", "Leaf", Some('/'), &["\\Noinferiors"]),
        mailbox("Entw&APw-rfe/x", "Entwürfe/x", Some('/'), &[]),
    ];
    let folders = build_folder_tree(mailboxes, &NamespaceList::single_personal(Some('/')));
    let found: Vec<&str> = folders.iter().map(|f| f.remote_path.as_str()).collect();
    assert_eq!(
        found,
        [
            "Entw&APw-rfe",
            "Entw&APw-rfe/x",
            "Gone",
            "INBOX",
            "INBOX/Sub",
            "Leaf"
        ]
    );
    assert_eq!(folders[0].name, "Entwürfe");
    assert!(folders[2].flags.contains(FolderFlags::IMAP_NOSELECT));
    assert!(folders[5].flags.contains(FolderFlags::IMAP_NOINFERIORS));
    assert_eq!(folders[4].parent_path.as_deref(), Some("INBOX"));
}

#[test]
fn a_flat_server_has_no_parents() {
    let folders = build_folder_tree(
        vec![mailbox("a/b", "a/b", None, &[])],
        &NamespaceList::single_personal(None),
    );
    assert_eq!(paths(&folders), [("a/b", "a/b", None)]);
}
