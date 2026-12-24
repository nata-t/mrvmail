//! Routing a command: the command log, the transcript, the state check, then
//! extensions before the base handlers (`_dispatchCommand`).
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::session::{Flow, SessionCtx};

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

/// The transcript's `C:` line, with passwords and SASL data masked.
fn transcript_line(command: &Command<'_>, raw: &str) -> String {
    let tag = command.tag.as_ref();
    match &command.body {
        CommandBody::Login { username, .. } => {
            format!(
                "{tag} LOGIN {} ***",
                String::from_utf8_lossy(username.as_ref())
            )
        }
        CommandBody::Authenticate { .. } => format!("{tag} {}", logged_name(&command.body)),
        _ => raw.trim_end().to_owned(),
    }
}

impl SessionCtx {
    pub(crate) async fn unparsed(&mut self, tag: &str, line: &str) -> io::Result<Flow> {
        self.options.transcript.client(line);
        let name = line.split(' ').nth(1).unwrap_or_default().to_uppercase();
        self.session.log.push(name);
        for extension in self.options.extensions.clone() {
            if let Some(flow) = extension.handle_unparsed(tag, line, self).await? {
                return Ok(flow);
            }
        }
        self.tagged(tag, "BAD parse error").await?;
        Ok(Flow::Continue)
    }

    // ANCHOR: dispatch
    pub(crate) async fn dispatch(
        &mut self,
        command: Command<'static>,
        raw: &str,
    ) -> io::Result<Flow> {
        self.options
            .transcript
            .client(&transcript_line(&command, raw));
        self.session.log.push(logged_name(&command.body));
        let tag = command.tag.as_ref().to_owned();
        if let Some(canned) = self.options.faults.take_response() {
            self.tagged(&tag, &canned).await?;
            return Ok(Flow::Continue);
        }
        if !self.state.allows(&command.body) {
            let text = format!(
                "BAD illegal command for current state {}",
                self.state.number()
            );
            self.tagged(&tag, &text).await?;
            return Ok(Flow::Continue);
        }
        for extension in self.options.extensions.clone() {
            if let Some(flow) = extension.handle(&command, self).await? {
                return Ok(flow);
            }
        }
        self.base_command(&tag, &command.body).await
    }
    // ANCHOR_END: dispatch

    async fn base_command(&mut self, tag: &str, body: &CommandBody<'static>) -> io::Result<Flow> {
        if let Some(flow) = self.auth_command(tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.mailbox_command(tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.list_command(tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.message_command(tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.append_copy_command(tag, body).await? {
            return Ok(flow);
        }
        if let Some(flow) = self.search_command(tag, body).await? {
            return Ok(flow);
        }
        self.tagged(tag, "BAD not implemented").await?;
        Ok(Flow::Continue)
    }
}
