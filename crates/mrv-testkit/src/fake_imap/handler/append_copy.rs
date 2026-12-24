//! APPEND and COPY (RFC 3501 §6.3.11, §6.4.7).
use std::io;

use imap_codec::imap_types::command::CommandBody;
use imap_codec::imap_types::datetime::DateTime;
use imap_codec::imap_types::extensions::binary::LiteralOrLiteral8;
use imap_codec::imap_types::flag::Flag;
use imap_codec::imap_types::sequence::SequenceSet;
use jiff::Timestamp;

use super::mailbox_cmds::Reply;
use super::names::mailbox_name;
use super::seqset::resolve;
use super::session::{Flow, SessionCtx};
use crate::fake_imap::model::FakeMessage;

impl SessionCtx {
    /// Runs `body` if it's APPEND or COPY; `None` otherwise.
    pub(crate) async fn append_copy_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        let reply = match body {
            CommandBody::Append {
                mailbox,
                flags,
                date,
                message,
            } => self.append(
                &mailbox_name(mailbox),
                appended(flags, date.as_ref(), message),
            ),
            CommandBody::Copy {
                sequence_set,
                mailbox,
                uid,
            } => self.copy(sequence_set, &mailbox_name(mailbox), *uid),
            _ => return Ok(None),
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }

    /// Adds the message; the selected mailbox hears of it with EXISTS.
    fn append(&self, target: &str, message: FakeMessage) -> Reply {
        let selected = self.selected().map(|(name, _)| name);
        let exists = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(target).filter(|m| m.is_selectable())?;
            mailbox.add_message(message);
            let count = mailbox.messages.len();
            Some((selected.as_deref() == Some(mailbox.name.as_str())).then_some(count))
        });
        match exists {
            // RFC 3501 §6.3.11: TRYCREATE tells the client to CREATE first.
            None => Reply::tagged("NO [TRYCREATE] no such mailbox"),
            Some(None) => Reply::tagged("OK APPEND completed"),
            Some(Some(count)) => Reply::lines(vec![
                format!("* {count} EXISTS"),
                "OK APPEND completed".to_owned(),
            ]),
        }
    }

    /// Copies with new UIDs in the target, flags and dates kept.
    fn copy(&self, set: &SequenceSet, target: &str, uid: bool) -> Reply {
        let Some((source, _)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        let copied = self.daemon(|daemon| {
            let from = daemon.mailbox(&source)?;
            let messages: Vec<FakeMessage> = resolve(from, set, uid)
                .iter()
                .map(|&i| from.messages[i].clone())
                .collect();
            let to = daemon.mailbox_mut(target).filter(|m| m.is_selectable())?;
            for message in messages {
                to.add_message(message);
            }
            Some(())
        });
        match copied {
            None => Reply::tagged("NO [TRYCREATE] no such mailbox"),
            Some(()) => Reply::tagged("OK COPY completed"),
        }
    }
}

/// The message APPEND adds: its flags, its date (or now), its bytes.
fn appended(
    flags: &[Flag<'_>],
    date: Option<&DateTime>,
    literal: &LiteralOrLiteral8<'_>,
) -> FakeMessage {
    let bytes = match literal {
        LiteralOrLiteral8::Literal(literal) => literal.data(),
        LiteralOrLiteral8::Literal8(literal) => literal.data.as_ref(),
    };
    let when = date.and_then(|d| Timestamp::from_second(d.as_ref().timestamp()).ok());
    let flags = flags.iter().map(ToString::to_string).collect();
    FakeMessage {
        flags,
        ..FakeMessage::new(bytes)
    }
    .with_internal_date(when.unwrap_or_else(Timestamp::now))
}
