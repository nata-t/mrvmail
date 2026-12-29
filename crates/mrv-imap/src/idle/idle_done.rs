//! Leaving IDLE (`nsImapProtocol::EndIdle`): send `DONE`, wait for the
//! tagged `OK`, and keep what the server reported on the way.
use std::time::Duration;

use imap_next::client::Event;
use imap_next::imap_types::response::Status;

use super::IdleSession;
use super::idle_event::{IdleEvent, event_of};
use crate::{Completed, ImapError};

/// How long `DONE` waits for its `OK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoneMode {
    /// Going back to work on this connection: 30 s.
    Normal,
    /// Shutting down: 5 s, so quitting never hangs on a silent server
    /// (`EndIdle(false)`).
    Shutdown,
}

impl DoneMode {
    #[must_use]
    pub fn wait(self) -> Duration {
        match self {
            Self::Normal => Duration::from_secs(30),
            Self::Shutdown => Duration::from_secs(5),
        }
    }
}

impl IdleSession<'_> {
    // ANCHOR: idle_done
    /// Sends `DONE` and waits for the tagged `OK`. Returns every event not
    /// handed out yet, including those read after `DONE`: RFC 2177 allows
    /// them, and Thunderbird syncs the folder for them.
    ///
    /// # Errors
    ///
    /// [`ImapError::Timeout`] when no `OK` comes within the mode's wait,
    /// `NO`/`BAD` as usual, and connection errors. On any error the
    /// connection is closed: its state is unknown.
    pub async fn done(mut self, mode: DoneMode) -> Result<Vec<IdleEvent>, ImapError> {
        let mut events: Vec<IdleEvent> = self.pending.drain(..).collect();
        if self.conn.wire.client_mut().set_idle_done().is_none() {
            return Err(self.fail(ImapError::protocol("DONE outside IDLE")));
        }
        self.conn.wire.set_limit(mode.wait());
        match self.read_until_tagged(&mut events).await {
            Ok(()) => Ok(events),
            Err(error) => Err(self.fail(error)),
        }
    }
    // ANCHOR_END: idle_done

    async fn read_until_tagged(&mut self, events: &mut Vec<IdleEvent>) -> Result<(), ImapError> {
        loop {
            let event = self.conn.wire.next().await?;
            self.conn.note_capabilities(&event);
            match event {
                Event::StatusReceived {
                    status: Status::Tagged(tagged),
                } if tagged.tag == self.tag => {
                    let completed = Completed {
                        data: Vec::new(),
                        untagged: Vec::new(),
                        status: tagged.body,
                    };
                    return completed.into_ok().map(|_| ());
                }
                other => match event_of(other)? {
                    Some(IdleEvent::Bye) => return Err(ImapError::Bye),
                    Some(event) => events.push(event),
                    None => {}
                },
            }
        }
    }
}
