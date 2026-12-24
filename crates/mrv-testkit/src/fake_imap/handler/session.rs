//! One connection: read a command, check the state allows it, run it.
use std::io;
use std::sync::{Arc, PoisonError};

use imap_codec::imap_types::command::{Command, CommandBody};

use super::mailbox_cmds::Reply;
use super::reader::{Incoming, read_command};
use super::state::State;
use crate::fake_imap::FakeImap;
use crate::fake_imap::model::FakeDaemon;
use crate::fake_server::Session;

/// What to do after a command.
pub(crate) enum Flow {
    Continue,
    Close,
}

/// Everything a command handler may read or change.
pub(crate) struct SessionCtx {
    pub(crate) session: Session,
    pub(crate) options: Arc<FakeImap>,
    pub(crate) state: State,
}

/// Runs one IMAP connection until `LOGOUT` or the client hangs up.
pub(crate) async fn serve(session: Session, options: Arc<FakeImap>) -> io::Result<()> {
    let mut ctx = SessionCtx {
        session,
        options,
        state: State::NotAuthenticated,
    };
    ctx.send("* OK IMAP4rev1 Fakeserver started up").await?;
    while let Some(incoming) = read_command(&mut ctx.session.conn).await? {
        let flow = match incoming {
            Incoming::Command(command) => ctx.dispatch(command).await?,
            Incoming::Unparsed { tag, line } => ctx.unparsed(&tag, &line).await?,
        };
        if let Flow::Close = flow {
            break;
        }
    }
    Ok(())
}

/// The name the command log records (Thunderbird's `_lastCommand`): the
/// mechanism for AUTHENTICATE (never the initial response), `UID` for UID
/// commands.
fn logged_name(body: &CommandBody<'_>) -> String {
    match body {
        CommandBody::Authenticate { mechanism, .. } => {
            format!("AUTHENTICATE {}", mechanism.as_ref().to_uppercase())
        }
        CommandBody::Fetch { uid: true, .. }
        | CommandBody::Store { uid: true, .. }
        | CommandBody::Search { uid: true, .. }
        | CommandBody::Copy { uid: true, .. }
        | CommandBody::Move { uid: true, .. }
        | CommandBody::ExpungeUid { .. } => format!("UID {}", body.name()),
        _ => body.name().to_owned(),
    }
}

impl SessionCtx {
    pub(crate) async fn send(&mut self, line: &str) -> io::Result<()> {
        self.session.conn.write_line(line).await
    }

    /// Runs `f` on the shared account. The lock is never held across an
    /// `await`.
    pub(crate) fn daemon<R>(&self, f: impl FnOnce(&mut FakeDaemon) -> R) -> R {
        let mut daemon = self
            .options
            .daemon
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        f(&mut daemon)
    }

    /// Sends the untagged lines of `reply`, then its last line tagged.
    pub(crate) async fn reply(&mut self, tag: &str, reply: Reply) -> io::Result<()> {
        let Some((last, untagged)) = reply.0.split_last() else {
            return Ok(());
        };
        let mut bytes = Vec::new();
        for line in untagged {
            bytes.extend_from_slice(line);
            bytes.extend_from_slice(b"\r\n");
        }
        bytes.extend_from_slice(format!("{tag} ").as_bytes());
        bytes.extend_from_slice(last);
        bytes.extend_from_slice(b"\r\n");
        self.session.conn.write_bytes(&bytes).await
    }

    /// Sends `<tag> <text>`.
    pub(crate) async fn tagged(&mut self, tag: &str, text: &str) -> io::Result<()> {
        self.send(&format!("{tag} {text}")).await
    }

    async fn unparsed(&mut self, tag: &str, line: &str) -> io::Result<Flow> {
        let name = line.split(' ').nth(1).unwrap_or_default().to_uppercase();
        self.session.log.push(name);
        self.tagged(tag, "BAD parse error").await?;
        Ok(Flow::Continue)
    }

    async fn dispatch(&mut self, command: Command<'static>) -> io::Result<Flow> {
        self.session.log.push(logged_name(&command.body));
        let tag = command.tag.as_ref().to_owned();
        if !self.state.allows(&command.body) {
            let text = format!(
                "BAD illegal command for current state {}",
                self.state.number()
            );
            self.tagged(&tag, &text).await?;
            return Ok(Flow::Continue);
        }
        let body = &command.body;
        if let Some(flow) = self.auth_command(&tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.mailbox_command(&tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.list_command(&tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.message_command(&tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.append_copy_command(&tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.search_command(&tag, body).await? {
            return Ok(flow);
        }
        self.tagged(&tag, "BAD not implemented").await?;
        Ok(Flow::Continue)
    }
}
