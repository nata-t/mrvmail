use super::FakeMessage;

/// One mailbox of the fake server (`Imapd.sys.mjs` `ImapMailbox`), named by
/// its full path (`Projects/2027`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeMailbox {
    pub name: String,
    /// LIST attributes as sent: `\Noselect`, `\Noinferiors`, `\NonExistent`,
    /// special-use ones such as `\Sent`.
    pub attributes: Vec<String>,
    pub subscribed: bool,
    pub uid_validity: u32,
    pub uid_next: u32,
    pub highest_modseq: u64,
    pub messages: Vec<FakeMessage>,
}

impl FakeMailbox {
    #[must_use]
    pub fn new(name: &str, uid_validity: u32) -> Self {
        Self {
            name: name.to_owned(),
            attributes: Vec::new(),
            subscribed: false,
            uid_validity,
            uid_next: 1,
            highest_modseq: 1,
            messages: Vec::new(),
        }
    }

    #[must_use]
    pub fn has_attribute(&self, attribute: &str) -> bool {
        self.attributes
            .iter()
            .any(|a| a.eq_ignore_ascii_case(attribute))
    }

    pub fn add_attribute(&mut self, attribute: &str) {
        if !self.has_attribute(attribute) {
            self.attributes.push(attribute.to_owned());
        }
    }

    /// RFC 5258 §3.4: `\NonExistent` implies `\Noselect`.
    #[must_use]
    pub fn is_selectable(&self) -> bool {
        !self.has_attribute("\\Noselect") && !self.has_attribute("\\NonExistent")
    }

    /// Appends the message with the next UID and a new MODSEQ; returns the UID.
    pub fn add_message(&mut self, mut message: FakeMessage) -> u32 {
        message.uid = self.uid_next;
        message.modseq = self.bump_modseq();
        self.uid_next += 1;
        self.messages.push(message);
        self.uid_next - 1
    }

    /// Records a change and returns the MODSEQ the changed message gets.
    pub fn bump_modseq(&mut self) -> u64 {
        self.highest_modseq += 1;
        self.highest_modseq
    }

    /// Removes `\Deleted` messages. Returns the sequence number of each as
    /// the `* n EXPUNGE` responses report them: each is counted after the
    /// earlier ones are gone (RFC 3501 §7.4.1), as `ImapMailbox.expunge` does.
    pub fn expunge(&mut self) -> Vec<u32> {
        let mut expunged = Vec::new();
        let mut index = 0;
        while index < self.messages.len() {
            if self.messages[index].has_flag("\\Deleted") {
                self.messages.remove(index);
                expunged.push(seq_number(index));
            } else {
                index += 1;
            }
        }
        if !expunged.is_empty() {
            self.bump_modseq();
        }
        expunged
    }

    /// The 1-based sequence number of the message with this UID.
    #[must_use]
    pub fn seq_of_uid(&self, uid: u32) -> Option<u32> {
        let index = self.messages.iter().position(|m| m.uid == uid)?;
        Some(seq_number(index))
    }

    #[must_use]
    pub fn unseen_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|m| !m.has_flag("\\Seen"))
            .count()
    }

    /// The sequence number of the first message without `\Seen`, for the
    /// `[UNSEEN n]` code of SELECT.
    #[must_use]
    pub fn first_unseen(&self) -> Option<u32> {
        let index = self.messages.iter().position(|m| !m.has_flag("\\Seen"))?;
        Some(seq_number(index))
    }
}

/// A mailbox holds far fewer than `u32::MAX` messages in any test.
fn seq_number(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}
