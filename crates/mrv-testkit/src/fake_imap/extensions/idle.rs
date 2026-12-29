//! IDLE (RFC 2177; `IMAP_RFC2177_extension`): the server says `+ idling`,
//! reports new messages in the selected mailbox while the client waits, and
//! ends on `DONE`. Tests steer it through [`super::IdleHub`].
use std::io;
use std::time::Duration;

use imap_codec::imap_types::command::{Command, CommandBody};
use tokio::sync::mpsc::UnboundedReceiver;

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

/// How often the idling session looks at its mailbox.
const POLL: Duration = Duration::from_millis(50);

pub struct Idle;

#[async_trait::async_trait]
impl ImapExtension for Idle {
    fn capabilities(&self) -> Vec<String> {
        vec!["IDLE".to_owned()]
    }

    // ANCHOR: idle
    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body != CommandBody::Idle {
            return Ok(None);
        }
        let tag = command.tag.as_ref().to_owned();
        let hub = ctx.options.idle.clone();
        send_all(ctx, hub.take_before_continuation()).await?;
        // Registered before the `+`, so a client that saw it can be sent to.
        let selected = ctx.selected().map_or_else(String::new, |(name, _)| name);
        let unsolicited = hub.register(&selected);
        ctx.send("+ idling").await?;
        if !wait_for_done(ctx, &selected, unsolicited).await? {
            return Ok(Some(Flow::Close));
        }
        send_all(ctx, hub.take_after_done()).await?;
        ctx.tagged(&tag, "OK IDLE terminated").await?;
        Ok(Some(Flow::Continue))
    }
    // ANCHOR_END: idle
}

/// Reports new messages and the hub's lines until `DONE`; `false` when
/// the client went away instead.
async fn wait_for_done(
    ctx: &mut SessionCtx,
    selected: &str,
    mut unsolicited: UnboundedReceiver<String>,
) -> io::Result<bool> {
    let mut known = ctx.message_count(selected);
    let mut others = ctx.other_counts(selected);
    loop {
        tokio::select! {
            line = ctx.session.conn.read_line() => {
                let Some(line) = line? else { return Ok(false) };
                if line.trim().eq_ignore_ascii_case("DONE") {
                    return Ok(true);
                }
            }
            Some(line) = unsolicited.recv() => ctx.send(&line).await?,
            () = tokio::time::sleep(POLL) => {
                let now = ctx.message_count(selected);
                if now.is_some() && now != known && !ctx.options.idle.is_quiet() {
                    ctx.send(&format!("* {} EXISTS", now.unwrap_or(0))).await?;
                }
                known = now;
                ctx.notify_others(selected, &mut others).await?;
            }
        }
    }
}

async fn send_all(ctx: &mut SessionCtx, lines: Vec<String>) -> io::Result<()> {
    for line in lines {
        ctx.send(&line).await?;
    }
    Ok(())
}

impl SessionCtx {
    /// How many messages a mailbox holds now, if it exists.
    fn message_count(&self, name: &str) -> Option<usize> {
        self.daemon(|daemon| daemon.mailbox(name).map(|m| m.messages.len()))
    }
}
