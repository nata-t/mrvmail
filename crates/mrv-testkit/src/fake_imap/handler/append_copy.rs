//! APPEND and COPY (RFC 3501 §6.3.11, §6.4.7). The model operations are
//! shared with UIDPLUS and MOVE, which add codes around the same work.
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

/// What an APPEND did (RFC 4315 `APPENDUID`).
pub(crate) struct Appended {
    pub(crate) uid_validity: u32,
    pub(crate) uid: u32,
    /// The new count, when the target is the selected mailbox.
    pub(crate) exists: Option<usize>,
}

/// What a COPY did (RFC 4315 `COPYUID`).
pub(crate) struct Copied {
    pub(crate) source_validity: u32,
    pub(crate) source_uids: Vec<u32>,
    pub(crate) target_uids: Vec<u32>,
}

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
            } => {
                let message = appended(flags, date.as_ref(), message);
                match self.add_message(&mailbox_name(mailbox), message) {
                    // RFC 3501 §6.3.11: TRYCREATE tells the client to CREATE first.
                    None => Reply::tagged("NO [TRYCREATE] no such mailbox"),
                    Some(added) => append_reply(&added, "OK APPEND completed"),
                }
            }
            CommandBody::Copy {
                sequence_set,
                mailbox,
                uid,
            } => match self.copy_messages(sequence_set, &mailbox_name(mailbox), *uid) {
                None => Reply::tagged("NO [TRYCREATE] no such mailbox"),
                Some(_) => Reply::tagged("OK COPY completed"),
            },
            _ => return Ok(None),
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }

    /// Adds the message to `target`; `None` when there is no such selectable
    /// mailbox.
    pub(crate) fn add_message(&self, target: &str, message: FakeMessage) -> Option<Appended> {
        let selected = self.selected().map(|(name, _)| name);
        self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(target).filter(|m| m.is_selectable())?;
            let uid = mailbox.add_message(message);
            let count = mailbox.messages.len();
            let is_selected = selected.as_deref() == Some(mailbox.name.as_str());
            Some(Appended {
                uid_validity: mailbox.uid_validity,
                uid,
                exists: is_selected.then_some(count),
            })
        })
    }

    /// Copies with new UIDs in the target, flags and dates kept.
    pub(crate) fn copy_messages(
        &self,
        set: &SequenceSet,
        target: &str,
        uid: bool,
    ) -> Option<Copied> {
        let (source, _) = self.selected()?;
        self.daemon(|daemon| {
            let from = daemon.mailbox(&source)?;
            let source_validity = from.uid_validity;
            let messages: Vec<FakeMessage> = resolve(from, set, uid)
                .iter()
                .map(|&i| from.messages[i].clone())
                .collect();
            let to = daemon.mailbox_mut(target).filter(|m| m.is_selectable())?;
            let source_uids = messages.iter().map(|m| m.uid).collect();
            let target_uids = messages.into_iter().map(|m| to.add_message(m)).collect();
            Some(Copied {
                source_validity,
                source_uids,
                target_uids,
            })
        })
    }
}

/// The APPEND reply: the selected mailbox hears of its new message with EXISTS.
pub(crate) fn append_reply(added: &Appended, tagged: &str) -> Reply {
    match added.exists {
        None => Reply::tagged(tagged),
        Some(count) => Reply::lines(vec![format!("* {count} EXISTS"), tagged.to_owned()]),
    }
}

/// The message APPEND adds: its flags, its date (or now), its bytes.
pub(crate) fn appended(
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
