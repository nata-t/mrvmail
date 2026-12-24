//! Gmail's `X-GM-EXT-1` (`IMAP_GMAIL_extension`): `X-GM-MSGID`, `X-GM-THRID`
//! and `X-GM-LABELS` in FETCH. `imap-types` has no item for them, so the raw
//! line is read here. Labels are a stub until Phase 19 models them: every
//! message reports none, and storing them is refused.
use std::io;

use imap_codec::imap_types::command::Command;
use imap_codec::imap_types::sequence::SequenceSet;

use super::ImapExtension;
use super::raw_args::arguments;
use crate::fake_imap::handler::{Reply, resolve, seq};
use crate::fake_imap::model::FakeMessage;
use crate::fake_imap::{Flow, SessionCtx};

pub struct Gmail;

#[async_trait::async_trait]
impl ImapExtension for Gmail {
    fn capabilities(&self) -> Vec<String> {
        vec!["X-GM-EXT-1".to_owned()]
    }

    async fn handle(&self, _: &Command<'static>, _: &mut SessionCtx) -> io::Result<Option<Flow>> {
        Ok(None)
    }

    async fn handle_unparsed(
        &self,
        tag: &str,
        line: &str,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let args = arguments(line);
        let uid = args.get(1).is_some_and(|a| a.eq_ignore_ascii_case("UID"));
        let verb_at = if uid { 2 } else { 1 };
        let verb = args.get(verb_at).map(|v| v.to_ascii_uppercase());
        if !line.to_ascii_uppercase().contains("X-GM-") {
            return Ok(None);
        }
        let reply = match (
            verb.as_deref(),
            args.get(verb_at + 1),
            args.get(verb_at + 2),
        ) {
            (Some("FETCH"), Some(set), Some(items)) => ctx.gmail_fetch(set, items, uid),
            (Some("STORE"), _, _) => Reply::tagged("NO X-GM-LABELS can't be stored yet"),
            _ => return Ok(None),
        };
        ctx.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }
}

impl SessionCtx {
    /// `UID FETCH set (X-GM-MSGID X-GM-THRID X-GM-LABELS FLAGS)`: the Gmail
    /// IDs are made from the UID, labels are empty.
    fn gmail_fetch(&self, set: &str, items: &str, uid: bool) -> Reply {
        let Some((name, _)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        let Ok(set) = SequenceSet::try_from(set) else {
            return Reply::tagged("BAD bad sequence set");
        };
        let items = items.to_ascii_uppercase();
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox(&name)?;
            let lines: Vec<String> = resolve(mailbox, &set, uid)
                .into_iter()
                .map(|index| gmail_line(&mailbox.messages[index], seq(index), &items))
                .collect();
            Some(lines)
        });
        match lines {
            None => Reply::tagged("NO mailbox no longer exists"),
            Some(mut lines) => {
                lines.push("OK FETCH completed".to_owned());
                Reply::lines(lines)
            }
        }
    }
}

/// One `* n FETCH (…)` with the Gmail items `items` names.
fn gmail_line(message: &FakeMessage, seq: u32, items: &str) -> String {
    let mut parts = vec![format!("UID {}", message.uid)];
    if items.contains("FLAGS") {
        parts.push(format!("FLAGS ({})", message.flags.join(" ")));
    }
    if items.contains("X-GM-MSGID") {
        parts.push(format!(
            "X-GM-MSGID {}",
            1_000_000_000_u64 + u64::from(message.uid)
        ));
    }
    if items.contains("X-GM-THRID") {
        parts.push(format!(
            "X-GM-THRID {}",
            2_000_000_000_u64 + u64::from(message.uid)
        ));
    }
    if items.contains("X-GM-LABELS") {
        parts.push("X-GM-LABELS ()".to_owned());
    }
    format!("* {seq} FETCH ({})", parts.join(" "))
}
