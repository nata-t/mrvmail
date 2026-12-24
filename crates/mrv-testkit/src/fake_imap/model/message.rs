use jiff::Timestamp;

/// One message in a fake mailbox (`Imapd.sys.mjs` `ImapMessage`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeMessage {
    pub uid: u32,
    /// System flags (`\Seen`) and keywords (`$Junk`), as sent on the wire.
    pub flags: Vec<String>,
    pub internal_date: Timestamp,
    pub raw: Vec<u8>,
    /// The mailbox's MODSEQ when this message last changed (RFC 7162 §3.1).
    pub modseq: u64,
}

impl FakeMessage {
    /// A message with no flags yet; [`FakeMailbox::add_message`] sets the
    /// UID and MODSEQ.
    ///
    /// [`FakeMailbox::add_message`]: super::FakeMailbox::add_message
    #[must_use]
    pub fn new(raw: impl Into<Vec<u8>>) -> Self {
        Self {
            uid: 0,
            flags: Vec::new(),
            internal_date: Timestamp::UNIX_EPOCH,
            raw: raw.into(),
            modseq: 0,
        }
    }

    #[must_use]
    pub fn with_flags(mut self, flags: &[&str]) -> Self {
        self.flags = flags.iter().map(|flag| (*flag).to_owned()).collect();
        self
    }

    #[must_use]
    pub fn with_internal_date(mut self, date: Timestamp) -> Self {
        self.internal_date = date;
        self
    }

    /// Flags compare without case, as RFC 3501 §2.3.2 says.
    #[must_use]
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f.eq_ignore_ascii_case(flag))
    }

    /// Adds the flag; `false` when it was already set.
    pub fn set_flag(&mut self, flag: &str) -> bool {
        if self.has_flag(flag) {
            return false;
        }
        self.flags.push(flag.to_owned());
        true
    }

    /// Removes the flag; `false` when it wasn't set.
    pub fn clear_flag(&mut self, flag: &str) -> bool {
        let before = self.flags.len();
        self.flags.retain(|f| !f.eq_ignore_ascii_case(flag));
        self.flags.len() != before
    }

    /// `RFC822.SIZE`: the octets of the raw message.
    #[must_use]
    pub fn size(&self) -> usize {
        self.raw.len()
    }
}
