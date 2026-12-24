/// Why a mailbox operation failed; the handler sends the text in a tagged `NO`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModelError {
    #[error("Mailbox already exists")]
    AlreadyExists,
    #[error("No such mailbox")]
    NoSuchMailbox,
    /// `ImapDaemon.createMailbox` never makes the levels above a new mailbox.
    #[error("Parent mailbox doesn't exist")]
    ParentMissing,
    #[error("Parent mailbox can't have children")]
    NoInferiors,
    /// RFC 3501 §6.3.4: deleting INBOX is an error.
    #[error("INBOX can't be deleted")]
    InboxNotDeletable,
    /// RFC 3501 §6.3.4: a `\Noselect` mailbox with children can't be deleted.
    #[error("Mailbox has children")]
    HasChildren,
}
