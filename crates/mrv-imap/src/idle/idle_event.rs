//! What the server says while a connection idles
//! (`nsImapProtocol::HandleIdleResponses`).
use std::time::Duration;

use imap_next::client::Event;
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::{Code, Data, Status};
use mrv_types::UidSet;

use super::IdleSession;
use crate::{ImapError, parse_vanished};

// ANCHOR: idle_event
/// One untagged response read during IDLE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdleEvent {
    /// `* n EXISTS`: the mailbox now holds `n` messages.
    Exists(u32),
    /// `* n EXPUNGE`: message number `n` is gone.
    Expunge(u32),
    /// `* VANISHED <uids>` (QRESYNC, RFC 7162 §3.2.10).
    Vanished(UidSet),
    /// `* n FETCH (…)`, such as a flag change made elsewhere.
    Fetch(u32),
    /// `* STATUS <mailbox> (…)`: another mailbox changed (NOTIFY, RFC 5465
    /// §5). The name is as the server sent it.
    Status(String),
    /// `* OK [NOTIFICATIONOVERFLOW]`: the server stopped sending NOTIFY
    /// events (§5.8); poll from now on.
    Overflow,
    /// `* BYE`: the server is closing the connection.
    Bye,
    /// Anything else, such as `* OK Still here` or `* 3 RECENT`. Lines the
    /// parser can't read at all (`* XFOO bar`) are dropped before this.
    Ignored,
}
// ANCHOR_END: idle_event

impl IdleSession<'_> {
    // ANCHOR: next_event
    /// The next event, or `None` when the server said nothing within
    /// `timeout`. Data kept from before the `+` comes first.
    ///
    /// # Errors
    ///
    /// When the connection breaks; the connection is closed then.
    pub async fn next_event(&mut self, timeout: Duration) -> Result<Option<IdleEvent>, ImapError> {
        if let Some(event) = self.pending.pop_front() {
            return Ok(Some(event));
        }
        self.conn.wire.set_limit(timeout);
        loop {
            let event = match self.conn.wire.next().await {
                Ok(event) => event,
                Err(ImapError::Timeout) => return Ok(None),
                Err(error) => return Err(self.fail(error)),
            };
            self.conn.note_capabilities(&event);
            match event_of(event) {
                Ok(Some(IdleEvent::Bye)) => return Err(self.fail(ImapError::Bye)),
                Ok(Some(event)) => return Ok(Some(event)),
                Ok(None) => {}
                Err(error) => return Err(self.fail(error)),
            }
        }
    }
    // ANCHOR_END: next_event
}

/// The idle event in a client event; `None` for the client's own
/// bookkeeping, such as `IdleCommandSent`.
pub(super) fn event_of(event: Event) -> Result<Option<IdleEvent>, ImapError> {
    Ok(match event {
        Event::DataReceived { data } => Some(from_data(&data)),
        Event::StatusReceived {
            status: Status::Untagged(body),
        } => Some(if is_overflow(body.code.as_ref()) {
            IdleEvent::Overflow
        } else {
            IdleEvent::Ignored
        }),
        Event::StatusReceived {
            status: Status::Bye(_),
        } => Some(IdleEvent::Bye),
        Event::StatusReceived {
            status: Status::Tagged(tagged),
        } => {
            let tag = tagged.tag.as_ref();
            return Err(ImapError::Protocol(format!("reply for unknown tag {tag}")));
        }
        _ => None,
    })
}

/// The idle event an untagged data line stands for.
pub(crate) fn from_data(data: &Data<'_>) -> IdleEvent {
    match data {
        Data::Exists(count) => IdleEvent::Exists(*count),
        Data::Expunge(seq) => IdleEvent::Expunge(seq.get()),
        Data::Fetch { seq, .. } => IdleEvent::Fetch(seq.get()),
        Data::Status { mailbox, .. } => IdleEvent::Status(mailbox_name(mailbox)),
        Data::Vanished { .. } => {
            parse_vanished(data).map_or(IdleEvent::Ignored, |v| IdleEvent::Vanished(v.uids))
        }
        _ => IdleEvent::Ignored,
    }
}

fn is_overflow(code: Option<&Code<'_>>) -> bool {
    matches!(code, Some(Code::Other(other)) if other.inner().eq_ignore_ascii_case(b"NOTIFICATIONOVERFLOW"))
}

/// The mailbox as the server named it, INBOX in its canonical case.
fn mailbox_name(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
    }
}
