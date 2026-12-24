//! Listing every mailbox (`nsImapProtocol::DiscoverMailboxList`): one LIST
//! per namespace, then LSUB for subscriptions and for subscribed names that
//! no longer exist, then INBOX on its own.
use std::collections::HashMap;

use imap_next::imap_types::core::QuotedChar;
use imap_next::imap_types::response::Data;

use super::NamespaceList;
use super::remote_mailbox::RemoteMailbox;
use super::zimbra::list_subscribed_is_broken;
use crate::connection::CapabilityFlags;
use crate::{ImapConnection, ImapError};

/// What the listing needs to know about the session.
#[derive(Debug, Clone)]
pub struct ListPlan {
    pub namespaces: NamespaceList,
    /// The server's ID list, for the Zimbra rule.
    pub server_id: Option<String>,
}

impl ImapConnection {
    // ANCHOR: list_mailboxes
    /// Every mailbox under every namespace, with its subscription, in the
    /// order the server listed them. A name listed in two namespaces appears
    /// once.
    ///
    /// # Errors
    ///
    /// When a LIST fails or the connection breaks. A partial listing is
    /// never returned, so a failed discovery can't delete folders.
    pub async fn list_mailboxes(
        &mut self,
        plan: &ListPlan,
    ) -> Result<Vec<RemoteMailbox>, ImapError> {
        let mut found = Found::default();
        for namespace in plan.namespaces.entries() {
            let pattern = format!("{}*", namespace.raw_prefix);
            let listed = self.list_command(&pattern, plan).await?;
            let subscribed = self
                .run_list(&format!("LSUB \"\" {}", quoted(&pattern)))
                .await?;
            found.merge(listed, &subscribed);
        }
        // DiscoverMailboxList always lists INBOX: a prefix such as `INBOX.`
        // doesn't cover INBOX itself.
        let inbox = self.run_list("LIST \"\" INBOX").await?;
        found.merge(inbox, &[]);
        Ok(found.mailboxes)
    }
    // ANCHOR_END: list_mailboxes

    /// LIST-EXTENDED with `RETURN (SUBSCRIBED …)` unless Zimbra breaks it;
    /// XLIST when the server has it but not SPECIAL-USE; plain LIST
    /// otherwise.
    async fn list_command(
        &mut self,
        pattern: &str,
        plan: &ListPlan,
    ) -> Result<Vec<RemoteMailbox>, ImapError> {
        let caps = &self.capabilities;
        let zimbra = plan
            .server_id
            .as_deref()
            .is_some_and(list_subscribed_is_broken);
        let command = if caps.has(CapabilityFlags::LIST_EXTENDED) && !zimbra {
            let special = if caps.has(CapabilityFlags::SPECIAL_USE) {
                " SPECIAL-USE"
            } else {
                ""
            };
            format!("LIST \"\" {} RETURN (SUBSCRIBED{special})", quoted(pattern))
        } else if caps.has(CapabilityFlags::XLIST) && !caps.has(CapabilityFlags::SPECIAL_USE) {
            format!("XLIST \"\" {}", quoted(pattern))
        } else {
            format!("LIST \"\" {}", quoted(pattern))
        };
        self.run_list(&command).await
    }

    /// One LIST-like command and the mailboxes it named.
    async fn run_list(&mut self, command: &str) -> Result<Vec<RemoteMailbox>, ImapError> {
        let completed = self.execute_raw(command).await?;
        ok_or_error(&completed)?;
        let utf8 = self.utf8_accept;
        let mailboxes = completed.data.iter().filter_map(|data| match data {
            Data::List {
                items,
                delimiter,
                mailbox,
            }
            | Data::Lsub {
                items,
                delimiter,
                mailbox,
            } => Some(RemoteMailbox::from_reply(
                items,
                delimiter.as_ref().map(QuotedChar::inner),
                mailbox,
                utf8,
            )),
            _ => None,
        });
        Ok(mailboxes.collect())
    }

    /// The hierarchy delimiter from `LIST "" ""`, for a server without
    /// NAMESPACE.
    ///
    /// # Errors
    ///
    /// When the command fails or the connection breaks.
    pub async fn hierarchy_delimiter(&mut self) -> Result<Option<char>, ImapError> {
        let completed = self.execute_raw("LIST \"\" \"\"").await?;
        ok_or_error(&completed)?;
        Ok(completed.data.iter().find_map(|data| match data {
            Data::List { delimiter, .. } => delimiter.as_ref().map(QuotedChar::inner),
            _ => None,
        }))
    }
}

fn ok_or_error(completed: &crate::Completed) -> Result<(), ImapError> {
    use imap_next::imap_types::response::StatusKind;
    let text = completed.status.text.to_string();
    match completed.status.kind {
        StatusKind::Ok => Ok(()),
        StatusKind::No => Err(ImapError::No { text }),
        StatusKind::Bad => Err(ImapError::Bad { text }),
    }
}

/// An IMAP quoted string for a pattern already in wire form.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The mailboxes so far, each name once.
#[derive(Default)]
struct Found {
    mailboxes: Vec<RemoteMailbox>,
    index: HashMap<String, usize>,
}

impl Found {
    /// LIST entries, subscribed if LSUB names them; LSUB-only names become
    /// ghosts (`test_lsub.js`).
    fn merge(&mut self, listed: Vec<RemoteMailbox>, subscribed: &[RemoteMailbox]) {
        let lsub: HashMap<&str, &RemoteMailbox> = subscribed
            .iter()
            .map(|m| (m.raw_name.as_str(), m))
            .collect();
        for mut mailbox in listed {
            mailbox.subscribed |= lsub.contains_key(mailbox.raw_name.as_str());
            self.add(mailbox);
        }
        for ghost in subscribed {
            if !self.index.contains_key(&ghost.raw_name) {
                self.add(ghost.clone().ghost());
            }
        }
    }

    fn add(&mut self, mailbox: RemoteMailbox) {
        if let Some(&at) = self.index.get(&mailbox.raw_name) {
            self.mailboxes[at].subscribed |= mailbox.subscribed;
            return;
        }
        self.index
            .insert(mailbox.raw_name.clone(), self.mailboxes.len());
        self.mailboxes.push(mailbox);
    }
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
