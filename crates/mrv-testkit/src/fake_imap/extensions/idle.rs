//! IDLE (RFC 2177; `IMAP_RFC2177_extension`): the server says `+ idling`,
//! reports new messages in the selected mailbox while the client waits, and
//! ends on `DONE`.
use std::io;
use std::time::Duration;

use imap_codec::imap_types::command::{Command, CommandBody};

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
        ctx.send("+ idling").await?;
        let selected = ctx.selected().map(|(name, _)| name);
        let mut known = selected.as_deref().and_then(|name| ctx.message_count(name));
        loop {
            tokio::select! {
                line = ctx.session.conn.read_line() => {
                    let Some(line) = line? else { return Ok(Some(Flow::Close)) };
                    if line.trim().eq_ignore_ascii_case("DONE") {
                        break;
                    }
                }
                () = tokio::time::sleep(POLL) => {
                    let now = selected.as_deref().and_then(|name| ctx.message_count(name));
                    if now.is_some() && now != known {
                        ctx.send(&format!("* {} EXISTS", now.unwrap_or(0))).await?;
                        known = now;
                    }
                }
            }
        }
        ctx.tagged(&tag, "OK IDLE terminated").await?;
        Ok(Some(Flow::Continue))
    }
    // ANCHOR_END: idle
}

impl SessionCtx {
    /// How many messages a mailbox holds now, if it exists.
    fn message_count(&self, name: &str) -> Option<usize> {
        self.daemon(|daemon| daemon.mailbox(name).map(|m| m.messages.len()))
    }
}
