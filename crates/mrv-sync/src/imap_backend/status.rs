//! The `STATUS` helpers of the IMAP backend (`nsImapMailFolder::UpdateStatus`).
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::status::StatusDataItem;
use mrv_imap::{CapabilityFlags, ImapError, MailboxStatus, Purpose, StatusItems};

use super::ImapBackend;
use crate::{BackendError, FolderStatus, MailBackend};

// ANCHOR: imap_folder_status
/// `STATUS` of one folder, with `HIGHESTMODSEQ` when the server has
/// CONDSTORE; a refusal means the folder can't be reported.
pub(crate) async fn folder_status(
    backend: &ImapBackend,
    path: &str,
) -> Result<FolderStatus, BackendError> {
    if Mailbox::try_from(path.to_owned()).is_err() {
        return Err(BackendError::NoSuchFolder(path.to_owned()));
    }
    let mut conn = backend.pool.checkout(Purpose::AnyAuthenticated).await?;
    let items = StatusItems {
        highest_modseq: conn.capabilities().has(CapabilityFlags::CONDSTORE),
    };
    match mrv_imap::status(&mut conn, path, items).await {
        Ok(status) => Ok(from_mailbox_status(status)),
        Err(ImapError::No { .. } | ImapError::Bad { .. }) => {
            Err(BackendError::NoSuchFolder(path.to_owned()))
        }
        Err(error) => Err(error.into()),
    }
}
// ANCHOR_END: imap_folder_status

fn from_mailbox_status(status: MailboxStatus) -> FolderStatus {
    FolderStatus {
        messages: status.messages.unwrap_or(0),
        unseen: status.unseen.unwrap_or(0),
        uid_next: status.uid_next,
        uid_validity: status.uid_validity,
        highest_modseq: status.highest_modseq,
    }
}

/// `STATUS` for each path, skipping folders the server won't report.
pub(crate) async fn one_by_one(
    backend: &ImapBackend,
    paths: &[String],
) -> Result<Vec<(String, FolderStatus)>, BackendError> {
    let mut statuses = Vec::with_capacity(paths.len());
    for path in paths {
        match backend.folder_status(path).await {
            Ok(status) => statuses.push((path.clone(), status)),
            Err(BackendError::NoSuchFolder(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(statuses)
}

/// The mailbox as sent, INBOX in its canonical case.
pub(crate) fn mailbox_text(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
    }
}

/// The items of a `* STATUS` line; unknown ones are ignored.
pub(crate) fn status_from_items(items: &[StatusDataItem]) -> FolderStatus {
    let mut status = FolderStatus::default();
    for item in items {
        match item {
            StatusDataItem::Messages(n) => status.messages = *n,
            StatusDataItem::Unseen(n) => status.unseen = *n,
            StatusDataItem::UidNext(n) => status.uid_next = Some(n.get()),
            StatusDataItem::UidValidity(n) => status.uid_validity = Some(n.get()),
            StatusDataItem::HighestModSeq(n) => status.highest_modseq = Some(*n),
            _ => {}
        }
    }
    status
}
