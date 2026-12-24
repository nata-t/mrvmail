use std::collections::BTreeMap;

use super::{FakeMailbox, FakeNamespace, ModelError, NamespaceKind};

pub const INBOX: &str = "INBOX";

// ANCHOR: fake_daemon
/// Every mailbox of one fake account, keyed by full name
/// (`Imapd.sys.mjs` `ImapDaemon`, flattened: no parent pointers).
#[derive(Debug, Clone)]
pub struct FakeDaemon {
    pub mailboxes: BTreeMap<String, FakeMailbox>,
    pub delimiter: char,
    pub namespaces: Vec<FakeNamespace>,
    next_uid_validity: u32,
}
// ANCHOR_END: fake_daemon

impl Default for FakeDaemon {
    fn default() -> Self {
        Self::new('/')
    }
}

impl FakeDaemon {
    /// An account with only INBOX, in one personal namespace `""`.
    #[must_use]
    pub fn new(delimiter: char) -> Self {
        let mut daemon = Self {
            mailboxes: BTreeMap::new(),
            delimiter,
            namespaces: vec![FakeNamespace::new("", delimiter, NamespaceKind::Personal)],
            next_uid_validity: 1,
        };
        let uid_validity = daemon.next_uid_validity();
        daemon.insert(FakeMailbox::new(INBOX, uid_validity));
        daemon
    }

    pub fn next_uid_validity(&mut self) -> u32 {
        self.next_uid_validity += 1;
        self.next_uid_validity - 1
    }

    /// INBOX is case-insensitive, also as the first level of a path
    /// (RFC 3501 §5.1).
    #[must_use]
    pub fn canonical(&self, name: &str) -> String {
        let head = name.get(..INBOX.len());
        let rest = name.get(INBOX.len()..).unwrap_or("");
        let inbox_path = rest.is_empty() || rest.starts_with(self.delimiter);
        match head {
            Some(head) if head.eq_ignore_ascii_case(INBOX) && inbox_path => {
                format!("{INBOX}{rest}")
            }
            _ => name.to_owned(),
        }
    }

    /// Adds a prepared mailbox as is, replacing one with the same name.
    pub fn insert(&mut self, mailbox: FakeMailbox) {
        self.mailboxes.insert(mailbox.name.clone(), mailbox);
    }

    /// The mailbox, unless it's missing or only `\NonExistent` (a subscribed
    /// name with no mailbox behind it).
    #[must_use]
    pub fn mailbox(&self, name: &str) -> Option<&FakeMailbox> {
        let mailbox = self.mailboxes.get(&self.canonical(name))?;
        (!mailbox.has_attribute("\\NonExistent")).then_some(mailbox)
    }

    pub fn mailbox_mut(&mut self, name: &str) -> Option<&mut FakeMailbox> {
        let mailbox = self.mailboxes.get_mut(&self.canonical(name))?;
        (!mailbox.has_attribute("\\NonExistent")).then_some(mailbox)
    }

    /// The name one level up, or `None` at the top.
    #[must_use]
    pub fn parent_of<'a>(&self, name: &'a str) -> Option<&'a str> {
        name.rsplit_once(self.delimiter).map(|(parent, _)| parent)
    }

    #[must_use]
    pub fn has_children(&self, name: &str) -> bool {
        let prefix = format!("{name}{}", self.delimiter);
        self.mailboxes.keys().any(|key| key.starts_with(&prefix))
    }

    /// CREATE (RFC 3501 §6.3.3). A trailing delimiter only says the mailbox
    /// will hold children; the levels above must exist already.
    ///
    /// # Errors
    ///
    /// When the mailbox exists, or its parent is missing or `\Noinferiors`.
    pub fn create_mailbox(&mut self, name: &str) -> Result<&mut FakeMailbox, ModelError> {
        let name = self.canonical(name.strip_suffix(self.delimiter).unwrap_or(name));
        if self.mailbox(&name).is_some() {
            return Err(ModelError::AlreadyExists);
        }
        self.check_parent(&name)?;
        // A subscribed `\NonExistent` name keeps its subscription.
        let subscribed = self.mailboxes.get(&name).is_some_and(|m| m.subscribed);
        let uid_validity = self.next_uid_validity();
        let mut mailbox = FakeMailbox::new(&name, uid_validity);
        mailbox.subscribed = subscribed;
        self.insert(mailbox);
        self.mailboxes
            .get_mut(&name)
            .ok_or(ModelError::NoSuchMailbox)
    }

    pub(super) fn check_parent(&self, name: &str) -> Result<(), ModelError> {
        let Some(parent) = self.parent_of(name) else {
            return Ok(());
        };
        match self.mailbox(parent) {
            None => Err(ModelError::ParentMissing),
            Some(parent) if parent.has_attribute("\\Noinferiors") => Err(ModelError::NoInferiors),
            Some(_) => Ok(()),
        }
    }
}
