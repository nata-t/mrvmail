//! LIST attributes to folder flags (`nsImapServerResponseParser::mailbox_list`,
//! `nsImapMailFolder::SetBoxFlags`; RFC 6154 special-use names, XLIST's
//! `\AllMail` and `\Spam`).
use mrv_types::FolderFlags;

use super::{NamespaceKind, RemoteMailbox};

/// Attribute, flags it sets. Compared without case.
const ATTRIBUTES: &[(&str, FolderFlags)] = &[
    ("\\Inbox", FolderFlags::INBOX),
    ("\\Drafts", FolderFlags::DRAFTS),
    ("\\Sent", FolderFlags::SENT_MAIL),
    ("\\Trash", FolderFlags::TRASH),
    ("\\Junk", FolderFlags::JUNK),
    ("\\Spam", FolderFlags::JUNK),
    ("\\Archive", FolderFlags::ARCHIVE),
    ("\\All", FolderFlags::ARCHIVE.union(FolderFlags::ALL_MAIL)),
    (
        "\\AllMail",
        FolderFlags::ARCHIVE.union(FolderFlags::ALL_MAIL),
    ),
    ("\\Noselect", FolderFlags::IMAP_NOSELECT),
    // RFC 5258 §3.4: \NonExistent implies \Noselect.
    ("\\NonExistent", FolderFlags::IMAP_NOSELECT),
    ("\\Noinferiors", FolderFlags::IMAP_NOINFERIORS),
];

// ANCHOR: folder_flags_for
/// The folder flags a listed mailbox gets: always `MAIL` and `IMAP_BOX`, its
/// namespace, its structure and special-use attributes. INBOX is Inbox by
/// name. Each role is kept to one folder later (`special_names.rs`).
#[must_use]
pub fn folder_flags_for(mailbox: &RemoteMailbox, kind: NamespaceKind) -> FolderFlags {
    let mut flags = FolderFlags::MAIL | FolderFlags::IMAP_BOX;
    flags |= match kind {
        NamespaceKind::Personal => FolderFlags::IMAP_PERSONAL,
        NamespaceKind::Shared => FolderFlags::IMAP_PUBLIC,
        NamespaceKind::OtherUsers => FolderFlags::IMAP_OTHER_USER,
    };
    for (attribute, set) in ATTRIBUTES {
        if mailbox.has(attribute) {
            flags |= *set;
        }
    }
    if mailbox.raw_name.eq_ignore_ascii_case("INBOX") {
        flags |= FolderFlags::INBOX;
    }
    flags
}
// ANCHOR_END: folder_flags_for

#[cfg(test)]
#[path = "special_use_tests.rs"]
mod listing_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn mailbox(name: &str, attributes: &[&str]) -> RemoteMailbox {
        let attributes = attributes.iter().map(|a| (*a).to_owned()).collect();
        RemoteMailbox {
            raw_name: name.into(),
            name: name.into(),
            delimiter: Some('/'),
            attributes,
            subscribed: true,
        }
    }

    #[test]
    fn special_use_attributes_become_roles() {
        let base = FolderFlags::MAIL | FolderFlags::IMAP_BOX | FolderFlags::IMAP_PERSONAL;
        let cases = [
            ("\\Sent", FolderFlags::SENT_MAIL),
            ("\\spam", FolderFlags::JUNK),
            ("\\All", FolderFlags::ARCHIVE | FolderFlags::ALL_MAIL),
            ("\\NonExistent", FolderFlags::IMAP_NOSELECT),
            ("\\Flagged", FolderFlags::empty()),
        ];
        for (attribute, role) in cases {
            assert_eq!(
                folder_flags_for(&mailbox("x", &[attribute]), NamespaceKind::Personal),
                base | role,
                "{attribute}"
            );
        }
    }

    #[test]
    fn inbox_by_name_and_namespaces_by_kind() {
        let inbox = folder_flags_for(&mailbox("INBOX", &[]), NamespaceKind::Personal);
        assert!(inbox.contains(FolderFlags::INBOX));
        let shared = folder_flags_for(&mailbox("shared/x", &[]), NamespaceKind::Shared);
        assert!(
            shared.contains(FolderFlags::IMAP_PUBLIC)
                && !shared.contains(FolderFlags::IMAP_PERSONAL)
        );
        let other = folder_flags_for(&mailbox("other/ann", &[]), NamespaceKind::OtherUsers);
        assert!(other.contains(FolderFlags::IMAP_OTHER_USER));
    }
}
