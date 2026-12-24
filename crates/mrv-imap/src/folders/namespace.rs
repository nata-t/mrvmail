//! Namespaces (RFC 2342; `nsImapNamespace.cpp`): where personal, other
//! users' and shared mailboxes live, and which one a name belongs to.
use imap_next::imap_types::core::QuotedChar;
use imap_next::imap_types::extensions::namespace::Namespace as WireNamespace;
use imap_next::imap_types::response::Data;

use super::mutf7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamespaceKind {
    Personal,
    OtherUsers,
    Shared,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Namespace {
    pub kind: NamespaceKind,
    /// The prefix as sent, for LIST patterns.
    pub raw_prefix: String,
    /// The prefix decoded: NAMESPACE runs before `ENABLE UTF8=ACCEPT`, so it
    /// is always modified UTF-7.
    pub prefix: String,
    pub delimiter: Option<char>,
}

impl Namespace {
    #[must_use]
    pub fn new(kind: NamespaceKind, raw_prefix: &str, delimiter: Option<char>) -> Self {
        let prefix = mutf7::decode(raw_prefix).unwrap_or_else(|| raw_prefix.to_owned());
        Self {
            kind,
            raw_prefix: raw_prefix.to_owned(),
            prefix,
            delimiter,
        }
    }

    /// `IsRootMailbox`: `shared` is the root of `shared/`.
    fn is_root(&self, name: &str) -> bool {
        match self.delimiter.and_then(|d| self.raw_prefix.strip_suffix(d)) {
            _ if self.raw_prefix.is_empty() => false,
            Some(root) => name == root,
            None => name == self.raw_prefix,
        }
    }

    /// `MailboxMatchesNamespace`: how much of `name` the namespace covers.
    fn match_length(&self, name: &str) -> Option<usize> {
        if self.raw_prefix.is_empty() {
            return Some(0);
        }
        if name.starts_with(&self.raw_prefix) {
            return Some(self.raw_prefix.len());
        }
        self.is_root(name).then_some(name.len())
    }
}

/// The server's namespaces, in the order it sent them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceList {
    entries: Vec<Namespace>,
}

impl NamespaceList {
    /// One personal namespace `""`: a server without NAMESPACE. The
    /// delimiter comes from `LIST "" ""`.
    #[must_use]
    pub fn single_personal(delimiter: Option<char>) -> Self {
        Self {
            entries: vec![Namespace::new(NamespaceKind::Personal, "", delimiter)],
        }
    }

    #[must_use]
    pub fn from_entries(entries: Vec<Namespace>) -> Self {
        Self { entries }
    }

    /// From a `* NAMESPACE` reply; `None` for other data.
    #[must_use]
    pub fn from_data(data: &Data<'_>) -> Option<Self> {
        let Data::Namespace {
            personal,
            other,
            shared,
        } = data
        else {
            return None;
        };
        let groups = [
            (NamespaceKind::Personal, personal),
            (NamespaceKind::OtherUsers, other),
            (NamespaceKind::Shared, shared),
        ];
        let entries = groups
            .into_iter()
            .flat_map(|(kind, list)| list.iter().map(move |ns| from_wire(kind, ns)))
            .collect();
        Some(Self { entries })
    }

    #[must_use]
    pub fn entries(&self) -> &[Namespace] {
        &self.entries
    }

    // ANCHOR: for_mailbox
    /// `GetNamespaceForMailbox`: INBOX is personal; otherwise the longest
    /// matching prefix, and on a tie the one listed later (nested
    /// namespaces such as `Public/` and `Public/Users/`).
    #[must_use]
    pub fn for_mailbox(&self, raw_name: &str) -> Option<&Namespace> {
        if raw_name.eq_ignore_ascii_case("INBOX") {
            return self.default_personal();
        }
        let mut best: Option<(usize, &Namespace)> = None;
        for namespace in self.entries.iter().rev() {
            let Some(length) = namespace.match_length(raw_name) else {
                continue;
            };
            if best.is_none_or(|(longest, _)| length > longest) {
                best = Some((length, namespace));
            }
        }
        best.map(|(_, namespace)| namespace)
    }
    // ANCHOR_END: for_mailbox

    /// `GetDefaultNamespaceOfType(personal)`: the first with an empty
    /// prefix, else the first personal one.
    #[must_use]
    pub fn default_personal(&self) -> Option<&Namespace> {
        let personal = || {
            self.entries
                .iter()
                .filter(|n| n.kind == NamespaceKind::Personal)
        };
        personal()
            .find(|n| n.raw_prefix.is_empty())
            .or_else(|| personal().next())
    }
}

fn from_wire(kind: NamespaceKind, namespace: &WireNamespace<'_>) -> Namespace {
    let prefix = String::from_utf8_lossy(namespace.prefix.as_ref()).into_owned();
    Namespace::new(
        kind,
        &prefix,
        namespace.delimiter.as_ref().map(QuotedChar::inner),
    )
}

#[cfg(test)]
#[path = "namespace_tests.rs"]
mod tests;
