//! The `STATUS` helpers of the IMAP backend (`nsImapMailFolder::UpdateStatus`).
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::status::StatusDataItem;

use super::ImapBackend;
use crate::{BackendError, FolderStatus, MailBackend};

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
            _ => {}
        }
    }
    status
}
