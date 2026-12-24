//! DELETE and RENAME on the fake daemon (`ImapDaemon.deleteMailbox` and the
//! rename path of `createMailbox`).
use super::daemon::INBOX;
use super::{FakeDaemon, FakeMailbox, ModelError};

impl FakeDaemon {
    /// DELETE (RFC 3501 §6.3.4). A mailbox with children loses its messages
    /// and becomes `\Noselect`; one without is removed, subscription and all.
    ///
    /// # Errors
    ///
    /// For INBOX, a missing mailbox, or a `\Noselect` one with children.
    pub fn delete_mailbox(&mut self, name: &str) -> Result<(), ModelError> {
        let name = self.canonical(name);
        if name == INBOX {
            return Err(ModelError::InboxNotDeletable);
        }
        let has_children = self.has_children(&name);
        let mailbox = self.mailbox_mut(&name).ok_or(ModelError::NoSuchMailbox)?;
        if !has_children {
            self.mailboxes.remove(&name);
            return Ok(());
        }
        if !mailbox.is_selectable() {
            return Err(ModelError::HasChildren);
        }
        mailbox.messages.clear();
        mailbox.add_attribute("\\Noselect");
        Ok(())
    }

    /// RENAME (RFC 3501 §6.3.5). Children move with the mailbox. Renaming
    /// INBOX moves its messages to the new name and leaves an empty INBOX.
    /// The renamed mailbox gets a new UIDVALIDITY, as in `createMailbox`.
    ///
    /// # Errors
    ///
    /// When the source is missing, the target exists, or the target's
    /// parent is missing or `\Noinferiors`.
    pub fn rename_mailbox(&mut self, from: &str, to: &str) -> Result<(), ModelError> {
        let (from, to) = (self.canonical(from), self.canonical(to));
        if self.mailbox(&from).is_none() {
            return Err(ModelError::NoSuchMailbox);
        }
        if self.mailbox(&to).is_some() {
            return Err(ModelError::AlreadyExists);
        }
        self.check_parent(&to)?;
        if from == INBOX {
            self.move_inbox_messages(&to);
            return Ok(());
        }
        for (old, new) in self.renamed_paths(&from, &to) {
            if let Some(mut mailbox) = self.mailboxes.remove(&old) {
                mailbox.name.clone_from(&new);
                if old == from {
                    mailbox.uid_validity = self.next_uid_validity();
                }
                self.mailboxes.insert(new, mailbox);
            }
        }
        Ok(())
    }

    fn move_inbox_messages(&mut self, to: &str) {
        let uid_validity = self.next_uid_validity();
        let mut target = FakeMailbox::new(to, uid_validity);
        if let Some(inbox) = self.mailboxes.get_mut(INBOX) {
            target.messages = std::mem::take(&mut inbox.messages);
            target.uid_next = target.messages.last().map_or(1, |m| m.uid + 1);
        }
        self.insert(target);
    }

    /// `from` and each `from/…` child, with the new names they get.
    fn renamed_paths(&self, from: &str, to: &str) -> Vec<(String, String)> {
        let child_prefix = format!("{from}{}", self.delimiter);
        self.mailboxes
            .keys()
            .filter(|key| *key == from || key.starts_with(&child_prefix))
            .map(|key| (key.clone(), format!("{to}{}", &key[from.len()..])))
            .collect()
    }
}
