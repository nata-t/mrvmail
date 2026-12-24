//! COMPRESS=DEFLATE (RFC 4978; `IMAP_RFC4978_extension`).
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

pub struct Compress;

#[async_trait::async_trait]
impl ImapExtension for Compress {
    fn capabilities(&self) -> Vec<String> {
        vec!["COMPRESS=DEFLATE".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Compress { .. } = &command.body else {
            return Ok(None);
        };
        let tag = command.tag.as_ref();
        if ctx.session.conn.is_compressed() {
            ctx.tagged(tag, "NO [COMPRESSIONACTIVE] DEFLATE active via COMPRESS")
                .await?;
            return Ok(Some(Flow::Continue));
        }
        let ok = format!("{tag} OK Begin compression.");
        ctx.options.transcript.server(ok.as_bytes());
        ctx.session
            .conn
            .start_deflate(format!("{ok}\r\n").as_bytes())
            .await?;
        Ok(Some(Flow::Continue))
    }
}
