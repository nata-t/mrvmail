//! Which mailbox a connection has selected, kept up to date as SELECT,
//! EXAMINE, CLOSE and UNSELECT run, so the pool can reuse a connection
//! already in the right mailbox.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::StatusKind;

/// What a command does to the selected mailbox, if anything.
pub(crate) enum SelectionChange {
    Select(String),
    Deselect,
}

pub(crate) fn selection_change(body: &CommandBody<'_>) -> Option<SelectionChange> {
    match body {
        CommandBody::Select { mailbox, .. } | CommandBody::Examine { mailbox, .. } => {
            Some(SelectionChange::Select(mailbox_text(mailbox)))
        }
        CommandBody::Close | CommandBody::Unselect => Some(SelectionChange::Deselect),
        _ => None,
    }
}

/// The selected mailbox after the change: a failed SELECT leaves none
/// (RFC 3501 §6.3.1).
pub(crate) fn after(change: SelectionChange, status: StatusKind) -> Option<String> {
    match change {
        SelectionChange::Select(name) if status == StatusKind::Ok => Some(name),
        SelectionChange::Select(_) | SelectionChange::Deselect => None,
    }
}

/// The name as sent; INBOX in its canonical case.
pub(crate) fn mailbox_text(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
    }
}
