//! ENABLE (RFC 5161): turns on the extensions the client asks for that the
//! server announces; `* ENABLED` lists them.
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::fake_imap::{Flow, SessionCtx};

/// The extensions ENABLE can turn on (RFC 7162, RFC 6855).
const ENABLEABLE: &[&str] = &["CONDSTORE", "QRESYNC", "UTF8=ACCEPT"];

pub struct Enable;

#[async_trait::async_trait]
impl ImapExtension for Enable {
    fn capabilities(&self) -> Vec<String> {
        vec!["ENABLE".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Enable { capabilities } = &command.body else {
            return Ok(None);
        };
        let announced: Vec<String> = ctx
            .options
            .extensions
            .iter()
            .flat_map(|e| e.capabilities())
            .collect();
        let mut enabled = Vec::new();
        for requested in capabilities.as_ref() {
            let name = requested.to_string().to_ascii_uppercase();
            if ENABLEABLE.contains(&name.as_str())
                && announced.contains(&name)
                && !enabled.contains(&name)
            {
                enabled.push(name);
            }
        }
        ctx.enabled.extend(enabled.iter().cloned());
        ctx.send(format!("* ENABLED {}", enabled.join(" ")).trim_end())
            .await?;
        ctx.tagged(command.tag.as_ref(), "OK Enabled").await?;
        Ok(Some(Flow::Continue))
    }
}
