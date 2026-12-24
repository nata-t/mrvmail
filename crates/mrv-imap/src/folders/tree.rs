//! From a flat listing to folders with parents (`nsImapIncomingServer::
//! PossibleImapMailbox`): split on the delimiter, add the missing levels as
//! `\Noselect` folders.
use std::collections::BTreeMap;

use mrv_types::{FolderFlags, RemoteFolder};

use super::{NamespaceList, RemoteMailbox};

// ANCHOR: build_folder_tree
/// Every mailbox as a folder, plus a `\Noselect` folder for each level the
/// server didn't list, parents first (sorted by path). `\NonExistent` counts
/// as `\Noselect` (RFC 5258 §3.4).
#[must_use]
pub fn build_folder_tree(
    mailboxes: Vec<RemoteMailbox>,
    namespaces: &NamespaceList,
) -> Vec<RemoteFolder> {
    let mut folders: BTreeMap<String, RemoteFolder> = BTreeMap::new();
    for mailbox in mailboxes {
        let delimiter = mailbox
            .delimiter
            .or_else(|| namespace_delimiter(namespaces, &mailbox.raw_name));
        let folder = folder_for(&mailbox, delimiter);
        add_missing_parents(&mut folders, &folder);
        folders.insert(folder.remote_path.clone(), folder);
    }
    folders.into_values().collect()
}
// ANCHOR_END: build_folder_tree

fn namespace_delimiter(namespaces: &NamespaceList, raw_name: &str) -> Option<char> {
    namespaces
        .for_mailbox(raw_name)
        .and_then(|namespace| namespace.delimiter)
}

fn folder_for(mailbox: &RemoteMailbox, delimiter: Option<char>) -> RemoteFolder {
    let remote_path = canonical_inbox(&mailbox.raw_name, delimiter);
    let name = leaf(&mailbox.name, delimiter);
    let mut flags = FolderFlags::MAIL | FolderFlags::IMAP_BOX;
    if mailbox.has("\\Noselect") || mailbox.has("\\NonExistent") {
        flags |= FolderFlags::IMAP_NOSELECT;
    }
    if mailbox.has("\\Noinferiors") {
        flags |= FolderFlags::IMAP_NOINFERIORS;
    }
    let parent_path = parent(&remote_path, delimiter);
    RemoteFolder {
        remote_path,
        name,
        parent_path,
        delimiter,
        flags,
        subscribed: mailbox.subscribed,
    }
}

/// `Inbox/Sub` → `INBOX/Sub`: INBOX is case-insensitive, also as a parent.
fn canonical_inbox(path: &str, delimiter: Option<char>) -> String {
    let first_len = delimiter.and_then(|d| path.find(d)).unwrap_or(path.len());
    if path[..first_len].eq_ignore_ascii_case("INBOX") {
        return format!("INBOX{}", &path[first_len..]);
    }
    path.to_owned()
}

fn parent(path: &str, delimiter: Option<char>) -> Option<String> {
    let delimiter = delimiter?;
    path.rsplit_once(delimiter)
        .map(|(parent, _)| parent.to_owned())
        .filter(|p| !p.is_empty())
}

fn leaf(name: &str, delimiter: Option<char>) -> String {
    match delimiter.and_then(|d| name.rsplit_once(d)) {
        Some((_, leaf)) if !leaf.is_empty() => leaf.to_owned(),
        _ => name.to_owned(),
    }
}

/// Each level above `folder` that isn't known yet, as an unselectable
/// folder: the server lists `a/b/c` without `a/b`.
fn add_missing_parents(folders: &mut BTreeMap<String, RemoteFolder>, folder: &RemoteFolder) {
    let mut next = folder.parent_path.clone();
    while let Some(path) = next {
        if folders.contains_key(&path) {
            return;
        }
        let name = leaf(
            &super::decode_mailbox_name(&path).unwrap_or_else(|| path.clone()),
            folder.delimiter,
        );
        next = parent(&path, folder.delimiter);
        let flags = FolderFlags::MAIL | FolderFlags::IMAP_BOX | FolderFlags::IMAP_NOSELECT;
        let missing = RemoteFolder {
            remote_path: path.clone(),
            name,
            parent_path: next.clone(),
            delimiter: folder.delimiter,
            flags,
            subscribed: false,
        };
        folders.insert(path, missing);
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
