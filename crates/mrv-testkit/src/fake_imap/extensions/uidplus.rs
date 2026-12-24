//! UIDPLUS (RFC 4315; `IMAP_RFC4315_extension`): `APPENDUID` and `COPYUID`
//! codes, and `UID EXPUNGE`. Thunderbird's fake leaves UID EXPUNGE out;
//! Phase 11 needs it, so it follows the RFC.
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};
use imap_codec::imap_types::mailbox::Mailbox;

use super::ImapExtension;
use super::condstore::sequence_set;
use crate::fake_imap::handler::{Copied, append_reply, appended, expunge_lines};
use crate::fake_imap::mutf7;
use crate::fake_imap::{Flow, SessionCtx};

pub struct UidPlus;

/// `[COPYUID validity source-uids target-uids]` (RFC 4315 §3).
pub(crate) fn copyuid_code(copied: &Copied) -> String {
    format!(
        "[COPYUID {} {} {}]",
        copied.source_validity,
        sequence_set(&copied.source_uids),
        sequence_set(&copied.target_uids)
    )
}

#[async_trait::async_trait]
impl ImapExtension for UidPlus {
    fn capabilities(&self) -> Vec<String> {
        vec!["UIDPLUS".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let tag = command.tag.as_ref();
        let reply = match &command.body {
            CommandBody::Append {
                mailbox,
                flags,
                date,
                message,
            } => {
                let message = appended(flags, date.as_ref(), message);
                match ctx.add_message(&name(mailbox), message) {
                    None => {
                        crate::fake_imap::handler::Reply::tagged("NO [TRYCREATE] no such mailbox")
                    }
                    Some(added) => {
                        let code = format!("[APPENDUID {} {}]", added.uid_validity, added.uid);
                        append_reply(&added, &format!("OK {code} APPEND completed"))
                    }
                }
            }
            CommandBody::Copy {
                sequence_set,
                mailbox,
                uid,
            } => match ctx.copy_messages(sequence_set, &name(mailbox), *uid) {
                None => crate::fake_imap::handler::Reply::tagged("NO [TRYCREATE] no such mailbox"),
                Some(copied) => crate::fake_imap::handler::Reply::tagged(&format!(
                    "OK {} COPY completed",
                    copyuid_code(&copied)
                )),
            },
            CommandBody::ExpungeUid { sequence_set } => ctx.uid_expunge(sequence_set),
            _ => return Ok(None),
        };
        ctx.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }
}

impl SessionCtx {
    /// `UID EXPUNGE set` (RFC 4315 §2.1): only `\Deleted` messages in the set go.
    fn uid_expunge(
        &self,
        set: &imap_codec::imap_types::sequence::SequenceSet,
    ) -> crate::fake_imap::handler::Reply {
        let Some((selected, read_only)) = self.selected() else {
            return crate::fake_imap::handler::Reply::tagged("BAD no mailbox selected");
        };
        if read_only {
            return crate::fake_imap::handler::Reply::tagged("NO mailbox is read-only");
        }
        let resync = self.is_enabled("QRESYNC");
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&selected)?;
            let uids: Vec<u32> = crate::fake_imap::handler::resolve(mailbox, set, true)
                .into_iter()
                .map(|i| mailbox.messages[i].uid)
                .collect();
            Some(expunge_lines(&mailbox.expunge_uids(&uids), resync))
        });
        let Some(mut lines) = lines else {
            return crate::fake_imap::handler::Reply::tagged("NO mailbox no longer exists");
        };
        lines.push(b"OK EXPUNGE completed".to_vec());
        crate::fake_imap::handler::Reply(lines)
    }
}

fn name(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => {
            let text = String::from_utf8_lossy(other.as_ref());
            mutf7::decode(&text).unwrap_or_else(|| text.into_owned())
        }
    }
}
