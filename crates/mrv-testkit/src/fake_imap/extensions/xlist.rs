//! XLIST (Gmail before SPECIAL-USE; `IMAP_GMAIL_extension`): LIST with
//! role attributes, and INBOX under a localized name with `\Inbox`.
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use super::raw_args::arguments;
use crate::fake_imap::handler::{ListRequest, list_lines};
use crate::fake_imap::{Flow, SessionCtx, mutf7};

pub struct Xlist {
    /// How INBOX is listed, such as `Posteingang` for a German account.
    pub inbox_name: String,
}

#[async_trait::async_trait]
impl ImapExtension for Xlist {
    fn capabilities(&self) -> Vec<String> {
        vec!["XLIST".to_owned()]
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
        let [_, verb, reference, pattern, ..] = args.as_slice() else {
            return Ok(None);
        };
        if !verb.eq_ignore_ascii_case("XLIST") {
            return Ok(None);
        }
        let (reference, pattern) = (decoded(reference), decoded(pattern));
        let request = ListRequest {
            verb: "XLIST",
            reference: &reference,
            pattern: &pattern,
            subscribed_only: false,
            mark_subscribed: false,
            children: ctx.has_capability("CHILDREN"),
        };
        let lines = ctx.daemon(|daemon| list_lines(daemon, &request));
        let localized = format!("\"{}\"", mutf7::encode(&self.inbox_name));
        for line in lines {
            let line = match line.strip_suffix(" \"INBOX\"") {
                Some(head) => format!(
                    "{} {localized}",
                    head.replacen("XLIST (", "XLIST (\\Inbox ", 1)
                ),
                None => line,
            };
            ctx.send(&line).await?;
        }
        ctx.tagged(tag, "OK XLIST completed").await?;
        Ok(Some(Flow::Continue))
    }
}

fn decoded(text: &str) -> String {
    mutf7::decode(text).unwrap_or_else(|| text.to_owned())
}
