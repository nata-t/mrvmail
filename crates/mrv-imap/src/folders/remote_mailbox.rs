//! One mailbox as LIST or LSUB reported it.
use imap_next::imap_types::flag::FlagNameAttribute;
use imap_next::imap_types::mailbox::Mailbox;

use super::mutf7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteMailbox {
    /// The name as sent, for commands (modified UTF-7 unless UTF8=ACCEPT).
    pub raw_name: String,
    /// The name decoded, for people.
    pub name: String,
    pub delimiter: Option<char>,
    /// LIST attributes as sent: `\Noselect`, `\HasChildren`, `\Sent`…
    pub attributes: Vec<String>,
    pub subscribed: bool,
}

impl RemoteMailbox {
    /// From a LIST, LSUB or XLIST reply. A trailing delimiter is dropped
    /// (`PossibleImapMailbox`); INBOX keeps its canonical case.
    pub(crate) fn from_reply(
        items: &[FlagNameAttribute<'_>],
        delimiter: Option<char>,
        mailbox: &Mailbox<'_>,
        utf8: bool,
    ) -> Self {
        let mut raw_name = match mailbox {
            Mailbox::Inbox => "INBOX".to_owned(),
            Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
        };
        if let Some(d) =
            delimiter.filter(|&d| raw_name.len() > d.len_utf8() && raw_name.ends_with(d))
        {
            raw_name.truncate(raw_name.len() - d.len_utf8());
        }
        if raw_name.eq_ignore_ascii_case("INBOX") {
            "INBOX".clone_into(&mut raw_name);
        }
        // XLIST lists INBOX under a localized name with `\Inbox`; SELECT
        // needs `INBOX` (nsImapServerResponseParser::mailbox, Gmail).
        if items
            .iter()
            .any(|item| item.to_string().eq_ignore_ascii_case("\\Inbox"))
        {
            "INBOX".clone_into(&mut raw_name);
        }
        let name = if utf8 {
            raw_name.clone()
        } else {
            mutf7::decode(&raw_name).unwrap_or_else(|| raw_name.clone())
        };
        let attributes = items.iter().map(ToString::to_string).collect();
        let mut mailbox = Self {
            raw_name,
            name,
            delimiter,
            attributes,
            subscribed: false,
        };
        mailbox.subscribed = mailbox.has("\\Subscribed");
        mailbox
    }

    /// A subscribed name LSUB knows but LIST doesn't: the mailbox is gone
    /// (RFC 5258 `\NonExistent`, kept as a Noselect folder as Thunderbird
    /// does).
    pub(crate) fn ghost(mut self) -> Self {
        for attribute in ["\\NonExistent", "\\Noselect"] {
            if !self.has(attribute) {
                self.attributes.push(attribute.to_owned());
            }
        }
        self.subscribed = true;
        self
    }

    /// Attributes compare without case (RFC 3501 §7.2.2).
    #[must_use]
    pub fn has(&self, attribute: &str) -> bool {
        self.attributes
            .iter()
            .any(|a| a.eq_ignore_ascii_case(attribute))
    }
}
