//! `STATUS` for one mailbox (RFC 3501 §6.3.10), with `HIGHESTMODSEQ` when
//! the server has CONDSTORE (RFC 7162 §3.1.2): the cheap "anything new?"
//! probe of `nsImapMailFolder::UpdateStatus`.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::Data;
use imap_next::imap_types::status::{StatusDataItem, StatusDataItemName};

use crate::{ImapConnection, ImapError};

/// Which optional items to ask for besides the counts and UIDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatusItems {
    /// `HIGHESTMODSEQ`; only for a server with CONDSTORE.
    pub highest_modseq: bool,
}

/// What `STATUS` said; an item the server left out is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MailboxStatus {
    pub messages: Option<u32>,
    pub unseen: Option<u32>,
    pub uid_next: Option<u32>,
    pub uid_validity: Option<u32>,
    pub highest_modseq: Option<u64>,
}

// ANCHOR: status
/// `STATUS mailbox (MESSAGES UIDNEXT UNSEEN UIDVALIDITY [HIGHESTMODSEQ])`.
///
/// # Errors
///
/// [`ImapError::No`] when the server won't report the mailbox (it is gone
/// or `\Noselect`), connection errors as they happen, and
/// [`ImapError::Protocol`] for a reply without a `* STATUS` line.
pub async fn status(
    conn: &mut ImapConnection,
    mailbox: &str,
    items: StatusItems,
) -> Result<MailboxStatus, ImapError> {
    let name = Mailbox::try_from(mailbox.to_owned())
        .map_err(|_| ImapError::protocol(format!("not a mailbox name: {mailbox}")))?;
    let mut names = vec![
        StatusDataItemName::Messages,
        StatusDataItemName::UidNext,
        StatusDataItemName::Unseen,
        StatusDataItemName::UidValidity,
    ];
    if items.highest_modseq {
        names.push(StatusDataItemName::HighestModSeq);
    }
    let command = CommandBody::Status {
        mailbox: name,
        item_names: names.into(),
    };
    let completed = conn.execute_ok(command).await?;
    completed
        .data
        .iter()
        .find_map(|data| match data {
            Data::Status { items, .. } => Some(from_items(items)),
            _ => None,
        })
        .ok_or_else(|| ImapError::protocol(format!("STATUS {mailbox} without a reply")))
}
// ANCHOR_END: status

fn from_items(items: &[StatusDataItem]) -> MailboxStatus {
    let mut status = MailboxStatus::default();
    for item in items {
        match item {
            StatusDataItem::Messages(n) => status.messages = Some(*n),
            StatusDataItem::Unseen(n) => status.unseen = Some(*n),
            StatusDataItem::UidNext(n) => status.uid_next = Some(n.get()),
            StatusDataItem::UidValidity(n) => status.uid_validity = Some(n.get()),
            StatusDataItem::HighestModSeq(n) => status.highest_modseq = Some(*n),
            _ => {}
        }
    }
    status
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
