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
        let name = decoded_name(&raw_name, utf8);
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

/// The name for people. With `UTF8=ACCEPT` on, names come as UTF-8 and are
/// kept; a name that is still valid modified UTF-7 with an escape in it is
/// decoded anyway, because Stalwart 0.13 lists in modified UTF-7 whatever
/// was enabled (RFC 6855 §3 forbids it, so a real UTF-8 name never looks
/// like that).
fn decoded_name(raw_name: &str, utf8: bool) -> String {
    let looks_encoded = raw_name.is_ascii() && raw_name.contains('&');
    if utf8 && !looks_encoded {
        return raw_name.to_owned();
    }
    mutf7::decode(raw_name).unwrap_or_else(|| raw_name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::decoded_name;

    #[test]
    fn utf8_names_are_kept_but_stray_modified_utf7_is_still_decoded() {
        assert_eq!(decoded_name("Caf\u{e9}", true), "Caf\u{e9}");
        assert_eq!(decoded_name("Caf&AOk-", true), "Caf\u{e9}");
        assert_eq!(decoded_name("Caf&AOk-", false), "Caf\u{e9}");
        assert_eq!(decoded_name("Tom & Jerry", true), "Tom & Jerry");
        assert_eq!(decoded_name("R&-D", false), "R&D");
    }
}
