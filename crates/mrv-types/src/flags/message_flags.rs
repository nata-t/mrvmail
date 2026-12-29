bitflags::bitflags! {
    // ANCHOR: message_flags
    /// Per-message flags, stored in `messages.flags`. Values from
    /// `TB/mailnews/base/public/nsMsgMessageFlags.idl`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct MessageFlags: u32 {
        const READ = 0x0000_0001;
        const REPLIED = 0x0000_0002;
        const MARKED = 0x0000_0004;
        const EXPUNGED = 0x0000_0008;
        /// The subject had a reply prefix, now stripped into `subject_key`.
        const HAS_RE = 0x0000_0010;
        /// A collapsed thread in Thunderbird's view.
        const ELIDED = 0x0000_0020;
        const FEED_MSG = 0x0000_0040;
        /// The full message is stored locally.
        const OFFLINE = 0x0000_0080;
        const WATCHED = 0x0000_0100;
        const SENDER_AUTHED = 0x0000_0200;
        const PARTIAL = 0x0000_0400;
        const QUEUED = 0x0000_0800;
        const FORWARDED = 0x0000_1000;
        const REDIRECTED = 0x0000_2000;
        /// Three bits of priority, kept for round-tripping `X-Mozilla-Status`.
        const PRIORITIES = 0x0000_E000;
        const NEW = 0x0001_0000;
        const IGNORED = 0x0004_0000;
        const IMAP_DELETED = 0x0020_0000;
        const MDN_REPORT_NEEDED = 0x0040_0000;
        const MDN_REPORT_SENT = 0x0080_0000;
        const TEMPLATE = 0x0100_0000;
        /// Three bits of the old label colors, before tags.
        const LABELS = 0x0E00_0000;
        /// Thunderbird's "has attachments" bit; import sets it as a hint from
        /// `multipart/mixed` until the body is parsed.
        const ATTACHMENT = 0x1000_0000;

        /// Bits that describe this session, never written to
        /// `X-Mozilla-Status` and dropped when reading it.
        const RUNTIME_ONLY = Self::ELIDED.bits() | Self::NEW.bits() | Self::OFFLINE.bits();

        /// Bits the IMAP server owns: a flag sync replaces exactly these
        /// (`nsImapMailFolder::NotifyMessageFlags`) and leaves the rest.
        const IMAP_SYNCED = Self::READ.bits() | Self::REPLIED.bits() | Self::MARKED.bits()
            | Self::IMAP_DELETED.bits() | Self::FORWARDED.bits() | Self::MDN_REPORT_SENT.bits();
    }
    // ANCHOR_END: message_flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_match_thunderbird() {
        assert_eq!(MessageFlags::READ.bits(), 0x1);
        assert_eq!(MessageFlags::MARKED.bits(), 0x4);
        assert_eq!(MessageFlags::HAS_RE.bits(), 0x10);
        assert_eq!(MessageFlags::NEW.bits(), 0x1_0000);
        assert_eq!(MessageFlags::ATTACHMENT.bits(), 0x1000_0000);
    }

    #[test]
    fn runtime_only_is_elided_new_and_offline() {
        assert_eq!(MessageFlags::RUNTIME_ONLY.bits(), 0x0001_00A0);
    }

    #[test]
    fn unknown_bits_are_dropped_when_reading() {
        let flags = MessageFlags::from_bits_truncate(0x0008_0001);
        assert_eq!(flags, MessageFlags::READ);
    }
}
