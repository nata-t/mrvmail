//! MOVE (RFC 6851; `IMAP_MOVE_extension`): copy, then remove from the
//! source, reporting the removals as EXPUNGE or VANISHED. With UIDPLUS the
//! untagged `OK [COPYUID …]` comes first (§3.3).
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use super::uidplus::copyuid_code;
use crate::fake_imap::handler::expunge_lines;
use crate::fake_imap::mutf7;
use crate::fake_imap::{Flow, SessionCtx};

pub struct Move;

#[async_trait::async_trait]
impl ImapExtension for Move {
    fn capabilities(&self) -> Vec<String> {
        vec!["MOVE".to_owned()]
    }

    // ANCHOR: move
    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Move {
            sequence_set,
            mailbox,
            uid,
        } = &command.body
        else {
            return Ok(None);
        };
        let tag = command.tag.as_ref();
        let target = target_name(mailbox);
        let Some(copied) = ctx.copy_messages(sequence_set, &target, *uid) else {
            ctx.tagged(tag, "NO [TRYCREATE] what mailbox?").await?;
            return Ok(Some(Flow::Continue));
        };
        if ctx.has_capability("UIDPLUS") {
            ctx.send(&format!("* OK {}", copyuid_code(&copied))).await?;
        }
        let resync = ctx.is_enabled("QRESYNC");
        let source = ctx.selected().map_or_else(String::new, |(name, _)| name);
        let removed = ctx.daemon(|daemon| {
            daemon
                .mailbox_mut(&source)
                .map_or_else(Vec::new, |m| m.remove_uids(&copied.source_uids))
        });
        for line in expunge_lines(&removed, resync) {
            ctx.send(&String::from_utf8_lossy(&line)).await?;
        }
        ctx.tagged(tag, "OK MOVE completed").await?;
        Ok(Some(Flow::Continue))
    }
    // ANCHOR_END: move
}

fn target_name(mailbox: &imap_codec::imap_types::mailbox::Mailbox<'_>) -> String {
    match mailbox {
        imap_codec::imap_types::mailbox::Mailbox::Inbox => "INBOX".to_owned(),
        imap_codec::imap_types::mailbox::Mailbox::Other(other) => {
            let text = String::from_utf8_lossy(other.as_ref());
            mutf7::decode(&text).unwrap_or_else(|| text.into_owned())
        }
    }
}
