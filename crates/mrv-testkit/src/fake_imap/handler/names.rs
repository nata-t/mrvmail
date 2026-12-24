//! Mailbox names between the wire (modified UTF-7, quoted) and the model
//! (plain Unicode).
use imap_codec::imap_types::mailbox::{ListMailbox, Mailbox};

use crate::fake_imap::model::INBOX;
use crate::fake_imap::mutf7;

/// The model's name for a mailbox argument. A name that isn't valid
/// modified UTF-7 is kept as sent.
pub(crate) fn mailbox_name(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => INBOX.to_owned(),
        Mailbox::Other(other) => from_wire(other.as_ref()),
    }
}

/// A LIST or LSUB pattern, with its `*` and `%` wildcards.
pub(crate) fn pattern_text(pattern: &ListMailbox<'_>) -> String {
    match pattern {
        ListMailbox::Token(token) => from_wire(token.as_ref()),
        ListMailbox::String(string) => from_wire(string.as_ref()),
    }
}

fn from_wire(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    mutf7::decode(&text).unwrap_or_else(|| text.into_owned())
}

/// A name as a quoted string in a response: modified UTF-7, with `\` and
/// `"` escaped (`ImapMailbox.displayName`).
pub(crate) fn quoted(name: &str) -> String {
    let escaped = mutf7::encode(name)
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// RFC 3501 §6.3.8: `*` matches anything, `%` anything but the delimiter.
pub(crate) fn matches(pattern: &str, name: &str, delimiter: char) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    matches_from(&pattern, &name, delimiter)
}

fn matches_from(pattern: &[char], name: &[char], delimiter: char) -> bool {
    let Some((&first, rest)) = pattern.split_first() else {
        return name.is_empty();
    };
    match first {
        '*' => (0..=name.len()).any(|skip| matches_from(rest, &name[skip..], delimiter)),
        '%' => {
            let limit = name
                .iter()
                .position(|&c| c == delimiter)
                .unwrap_or(name.len());
            (0..=limit).any(|skip| matches_from(rest, &name[skip..], delimiter))
        }
        literal => name.first() == Some(&literal) && matches_from(rest, &name[1..], delimiter),
    }
}
