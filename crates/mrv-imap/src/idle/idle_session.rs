//! Entering IDLE (`nsImapProtocol::Idle`): send `IDLE`, wait for the `+`,
//! and keep any untagged data that came first.
use std::collections::VecDeque;

use imap_next::client::Event;
use imap_next::imap_types::command::{Command, CommandBody};
use imap_next::imap_types::core::Tag;
use imap_next::imap_types::response::Status;

use super::idle_event::{IdleEvent, event_of};
use crate::connection::COMMAND_TIMEOUT;
use crate::{ImapConnection, ImapError};

/// A connection in IDLE. It borrows the connection until
/// [`IdleSession::done`] gives it back.
pub struct IdleSession<'c> {
    pub(super) conn: &'c mut ImapConnection,
    pub(super) tag: Tag<'static>,
    /// Read but not handed out yet, such as data that came before the `+`.
    pub(super) pending: VecDeque<IdleEvent>,
}

impl<'c> IdleSession<'c> {
    // ANCHOR: idle_start
    /// Sends `IDLE` (RFC 2177 §3) and waits for the continuation. Untagged
    /// data may come before the `+`; it is kept and handed out first by
    /// [`IdleSession::next_event`], as Thunderbird treats it like later
    /// idle data.
    ///
    /// # Errors
    ///
    /// [`ImapError::IdleRejected`] for a tagged `NO` or `BAD`: the server
    /// is then treated as one without IDLE, and the connection stays
    /// usable. Connection errors and `BYE` close it.
    pub async fn start(conn: &'c mut ImapConnection) -> Result<Self, ImapError> {
        let tag = conn.next_tag();
        conn.wire.set_limit(COMMAND_TIMEOUT);
        let command = Command {
            tag: tag.clone(),
            body: CommandBody::Idle,
        };
        conn.wire.client_mut().enqueue_command(command);
        let mut session = Self {
            conn,
            tag,
            pending: VecDeque::new(),
        };
        match session.await_continuation().await {
            Ok(()) => Ok(session),
            Err(error @ ImapError::IdleRejected { .. }) => Err(error),
            Err(error) => Err(session.fail(error)),
        }
    }
    // ANCHOR_END: idle_start

    async fn await_continuation(&mut self) -> Result<(), ImapError> {
        loop {
            let event = self.conn.wire.next().await?;
            self.conn.note_capabilities(&event);
            match event {
                Event::IdleAccepted { .. } => return Ok(()),
                Event::IdleRejected { status, .. } => return Err(rejected(status)),
                other => match event_of(other)? {
                    Some(IdleEvent::Bye) => return Err(ImapError::Bye),
                    Some(event) => self.pending.push_back(event),
                    None => {}
                },
            }
        }
    }
}

impl IdleSession<'_> {
    /// Closes the connection after an error: its state is unknown.
    pub(super) fn fail(&mut self, error: ImapError) -> ImapError {
        self.conn.wire.close();
        error
    }
}

fn rejected(status: Status<'static>) -> ImapError {
    match status {
        Status::Tagged(tagged) => ImapError::IdleRejected {
            text: tagged.body.text.to_string(),
        },
        Status::Untagged(body) => ImapError::IdleRejected {
            text: body.text.to_string(),
        },
        Status::Bye(_) => ImapError::Bye,
    }
}
