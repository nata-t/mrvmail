use mrv_types::FolderFlags;

// ANCHOR: default_folders
/// Thunderbird's `kDefaultFolders` (`TB/mailnews/local/src/
/// nsLocalMailFolder.cpp`): the special folders of a local account, in the
/// order the sidebar shows them.
const DEFAULT_FOLDERS: [(&str, FolderFlags); 8] = [
    ("Inbox", FolderFlags::INBOX),
    ("Sent", FolderFlags::SENT_MAIL),
    ("Drafts", FolderFlags::DRAFTS),
    ("Templates", FolderFlags::TEMPLATES),
    ("Trash", FolderFlags::TRASH),
    ("Unsent Messages", FolderFlags::QUEUE),
    ("Junk", FolderFlags::JUNK),
    ("Archives", FolderFlags::ARCHIVE),
];
// ANCHOR_END: default_folders

/// The special-use flag and sidebar position for a top-level folder name.
/// Matching ignores case, so an IMAP store's `INBOX` is the Inbox too;
/// Thunderbird's local list compares exactly.
#[must_use]
pub fn default_folder(name: &str) -> Option<(FolderFlags, i64)> {
    (0_i64..)
        .zip(DEFAULT_FOLDERS)
        .find(|(_, (known, _))| name.eq_ignore_ascii_case(known))
        .map(|(position, (_, flags))| (flags, position))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names_get_their_flag_and_position() {
        assert_eq!(default_folder("Inbox"), Some((FolderFlags::INBOX, 0)));
        assert_eq!(default_folder("INBOX"), Some((FolderFlags::INBOX, 0)));
        assert_eq!(
            default_folder("Unsent Messages"),
            Some((FolderFlags::QUEUE, 5))
        );
        assert_eq!(default_folder("Archives"), Some((FolderFlags::ARCHIVE, 7)));
    }

    #[test]
    fn other_names_are_plain_folders() {
        assert_eq!(default_folder("Work"), None);
        assert_eq!(default_folder("Sent Items"), None);
    }
}
