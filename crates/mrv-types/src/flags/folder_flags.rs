bitflags::bitflags! {
    // ANCHOR: folder_flags
    /// Per-folder flags, stored in `folders.flags`. Values from
    /// `TB/mailnews/base/public/nsMsgFolderFlags.idl`; its unused bits are left
    /// out.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct FolderFlags: u32 {
        const NEWSGROUP = 0x0000_0001;
        const MAIL = 0x0000_0004;
        const DIRECTORY = 0x0000_0008;
        const ELIDED = 0x0000_0010;
        const VIRTUAL = 0x0000_0020;
        const TRASH = 0x0000_0100;
        const SENT_MAIL = 0x0000_0200;
        const DRAFTS = 0x0000_0400;
        /// Unsent Messages (the outbox).
        const QUEUE = 0x0000_0800;
        const INBOX = 0x0000_1000;
        const IMAP_BOX = 0x0000_2000;
        const ARCHIVE = 0x0000_4000;
        const ALL_MAIL = 0x0000_8000;
        const IMAP_PERSONAL = 0x0008_0000;
        const IMAP_PUBLIC = 0x0010_0000;
        const IMAP_OTHER_USER = 0x0020_0000;
        const TEMPLATES = 0x0040_0000;
        const PERSONAL_SHARED = 0x0080_0000;
        const IMAP_NOSELECT = 0x0100_0000;
        const IMAP_NOINFERIORS = 0x0400_0000;
        const OFFLINE = 0x0800_0000;
        const OFFLINE_EVENTS = 0x1000_0000;
        const CHECK_NEW = 0x2000_0000;
        const JUNK = 0x4000_0000;
        const FAVORITE = 0x8000_0000;

        /// The folders with a special role and icon.
        const SPECIAL_USE = Self::INBOX.bits() | Self::DRAFTS.bits() | Self::TRASH.bits()
            | Self::SENT_MAIL.bits() | Self::TEMPLATES.bits() | Self::JUNK.bits()
            | Self::ARCHIVE.bits() | Self::QUEUE.bits();
    }
    // ANCHOR_END: folder_flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_match_thunderbird() {
        assert_eq!(FolderFlags::TRASH.bits(), 0x100);
        assert_eq!(FolderFlags::SENT_MAIL.bits(), 0x200);
        assert_eq!(FolderFlags::INBOX.bits(), 0x1000);
        assert_eq!(FolderFlags::TEMPLATES.bits(), 0x40_0000);
        assert_eq!(FolderFlags::JUNK.bits(), 0x4000_0000);
        assert_eq!(FolderFlags::FAVORITE.bits(), 0x8000_0000);
    }

    #[test]
    fn special_use_covers_the_eight_default_folders() {
        assert_eq!(FolderFlags::SPECIAL_USE.iter().count(), 8);
        assert!(FolderFlags::SPECIAL_USE.contains(FolderFlags::QUEUE));
        assert!(!FolderFlags::SPECIAL_USE.contains(FolderFlags::MAIL));
    }
}
