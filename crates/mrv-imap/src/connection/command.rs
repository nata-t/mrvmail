//! Running one command: send it, gather the untagged responses, end at its
//! tagged status.
use imap_next::client::Event;
use imap_next::imap_types::command::{Command, CommandBody};
use imap_next::imap_types::core::Tag;
use imap_next::imap_types::response::{Code, Data, Status, StatusBody, StatusKind, Tagged};

use super::connect::{ImapConnection, from_list};
use super::{selection, timeouts};
use crate::ImapError;

/// What a command got back.
#[derive(Debug)]
pub struct Completed {
    /// Untagged data, such as `* CAPABILITY` or `* LIST`.
    pub data: Vec<Data<'static>>,
    /// Untagged `OK`, `NO` and `BAD`, such as `* OK [UIDNEXT 5]`.
    pub untagged: Vec<StatusBody<'static>>,
    /// The tagged status.
    pub status: StatusBody<'static>,
}

impl Completed {
    /// The reply itself, or a `NO` or `BAD` as an error.
    ///
    /// # Errors
    ///
    /// [`ImapError::No`] and [`ImapError::Bad`].
    pub fn into_ok(self) -> Result<Self, ImapError> {
        let text = self.status.text.to_string();
        match self.status.kind {
            StatusKind::Ok => Ok(self),
            StatusKind::No => Err(ImapError::No { text }),
            StatusKind::Bad => Err(ImapError::Bad { text }),
        }
    }
}

impl ImapConnection {
    pub(crate) fn next_tag(&mut self) -> Tag<'static> {
        self.tags += 1;
        Tag::unvalidated(format!("M{}", self.tags))
    }

    /// Runs `body` and returns whatever it ended with, `NO` and `BAD` too.
    ///
    /// # Errors
    ///
    /// When the connection breaks, the server says `BYE`, or a tagged reply
    /// doesn't belong to this command.
    pub async fn execute(&mut self, body: CommandBody<'static>) -> Result<Completed, ImapError> {
        self.wire.set_limit(timeouts::for_command(&body));
        let change = selection::selection_change(&body);
        let (name, started) = (body.name(), std::time::Instant::now());
        let result = self.run(body).await;
        tracing::debug!(
            command = name,
            ms = started.elapsed().as_millis(),
            codes = ?result.as_ref().map_or_default(response_codes),
            "imap: command answered"
        );
        match (&result, change) {
            (Ok(completed), Some(change)) => {
                self.selected = selection::after(change, completed.status.kind);
            }
            // The session can't be trusted after any of these.
            (
                Err(
                    ImapError::Timeout
                    | ImapError::Protocol(_)
                    | ImapError::Network(_)
                    | ImapError::Bye,
                ),
                _,
            ) => {
                self.wire.close();
            }
            _ => {}
        }
        result
    }

    async fn run(&mut self, body: CommandBody<'static>) -> Result<Completed, ImapError> {
        let tag = self.next_tag();
        self.wire.client_mut().enqueue_command(Command {
            tag: tag.clone(),
            body,
        });
        self.collect(&tag).await
    }

    /// Sends `text` as written, after a tag: for the commands `imap-types`
    /// can't express, such as LIST with `RETURN` options or XLIST
    /// (decision 0009). The replies are read as for any command.
    ///
    /// # Errors
    ///
    /// As [`ImapConnection::execute`].
    pub async fn execute_raw(&mut self, text: &str) -> Result<Completed, ImapError> {
        let tag = self.next_tag();
        self.wire.set_limit(timeouts::COMMAND);
        let line = format!("{} {text}\r\n", tag.as_ref());
        let result = match self.wire.write(line.as_bytes()).await {
            Ok(()) => self.collect(&tag).await,
            Err(error) => Err(error),
        };
        if result.is_err() {
            self.wire.close();
        }
        result
    }

    /// The responses up to the tagged status for `tag`.
    async fn collect(&mut self, tag: &Tag<'static>) -> Result<Completed, ImapError> {
        let (mut data, mut untagged) = (Vec::new(), Vec::new());
        loop {
            let event = self.wire.next().await?;
            self.note_capabilities(&event);
            match event {
                Event::DataReceived { data: item } => data.push(item),
                Event::StatusReceived {
                    status: Status::Untagged(body),
                } => untagged.push(body),
                Event::StatusReceived {
                    status: Status::Tagged(tagged),
                } if tagged.tag == *tag => {
                    return Ok(Completed {
                        data,
                        untagged,
                        status: tagged.body,
                    });
                }
                // test_imapOutOfStepResponse.js: a reply to a command we
                // didn't send means the session is lost.
                Event::StatusReceived {
                    status: Status::Tagged(tagged),
                } => {
                    return Err(ImapError::protocol(format!(
                        "reply for unknown tag {}",
                        tagged.tag.as_ref()
                    )));
                }
                Event::StatusReceived {
                    status: Status::Bye(_),
                } => return Err(ImapError::Bye),
                Event::CommandRejected { status, .. } => return rejected(status, data, untagged),
                _ => {}
            }
        }
    }

    /// Servers announce new capabilities in `* CAPABILITY` or a
    /// `[CAPABILITY …]` code, notably in the `OK` to a login
    /// (`nsImapServerResponseParser::capability_data`).
    pub(crate) fn note_capabilities(&mut self, event: &Event) {
        let list = match event {
            Event::DataReceived {
                data: Data::Capability(list),
            } => list.as_ref(),
            Event::StatusReceived {
                status: Status::Tagged(Tagged { body, .. }) | Status::Untagged(body),
            }
            | Event::AuthenticateStatusReceived {
                status: Status::Tagged(Tagged { body, .. }),
                ..
            } => match &body.code {
                Some(Code::Capability(list)) => list.as_ref(),
                _ => return,
            },
            _ => return,
        };
        self.capabilities = from_list(list);
        self.capability_updates += 1;
    }

    /// Runs `body`; a `NO` or `BAD` becomes an error.
    ///
    /// # Errors
    ///
    /// As [`ImapConnection::execute`], plus [`ImapError::No`] and
    /// [`ImapError::Bad`].
    pub async fn execute_ok(&mut self, body: CommandBody<'static>) -> Result<Completed, ImapError> {
        self.execute(body).await?.into_ok()
    }
}

/// The server refused a literal: that ends the command.
fn rejected(
    status: Status<'static>,
    data: Vec<Data<'static>>,
    untagged: Vec<StatusBody<'static>>,
) -> Result<Completed, ImapError> {
    match status {
        Status::Tagged(tagged) => Ok(Completed {
            data,
            untagged,
            status: tagged.body,
        }),
        Status::Bye(_) => Err(ImapError::Bye),
        Status::Untagged(_) => Err(ImapError::protocol("literal refused without a tag")),
    }
}

/// The response codes of a reply, `[THROTTLED]` and the like, for the log.
fn response_codes(completed: &Completed) -> Vec<String> {
    completed
        .untagged
        .iter()
        .chain(std::iter::once(&completed.status))
        .filter_map(|body| body.code.as_ref().map(|code| format!("{code:?}")))
        .collect()
}
