//! LIST-EXTENDED (RFC 5258; `IMAP_RFC5258_extension`): the `SUBSCRIBED`
//! selection option and the `SUBSCRIBED` and `SPECIAL-USE` return options.
//! `imap-types` has no command for them, so the raw line is read here.
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use super::raw_args::arguments;
use crate::fake_imap::handler::{ListRequest, list_lines};
use crate::fake_imap::{Flow, SessionCtx, mutf7};

pub struct ListExtended;

#[async_trait::async_trait]
impl ImapExtension for ListExtended {
    fn capabilities(&self) -> Vec<String> {
        vec!["LIST-EXTENDED".to_owned()]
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
        if !args
            .get(1)
            .is_some_and(|verb| verb.eq_ignore_ascii_case("LIST"))
        {
            return Ok(None);
        }
        let mut rest = &args[2..];
        let subscribed_only = rest.first().is_some_and(|first| {
            line.contains(&format!("LIST ({first})")) && first.eq_ignore_ascii_case("SUBSCRIBED")
        });
        if subscribed_only {
            rest = &rest[1..];
        }
        let [reference, pattern, tail @ ..] = rest else {
            ctx.tagged(tag, "BAD LIST needs a reference and a pattern")
                .await?;
            return Ok(Some(Flow::Continue));
        };
        let mark_subscribed = tail.windows(2).any(|w| {
            w[0].eq_ignore_ascii_case("RETURN") && w[1].to_ascii_uppercase().contains("SUBSCRIBED")
        });
        let (reference, pattern) = (decoded(reference), decoded(pattern));
        let request = ListRequest {
            verb: "LIST",
            reference: &reference,
            pattern: &pattern,
            subscribed_only,
            mark_subscribed,
        };
        let lines = ctx.daemon(|daemon| list_lines(daemon, &request));
        for line in lines {
            ctx.send(&line).await?;
        }
        ctx.tagged(tag, "OK LIST completed").await?;
        Ok(Some(Flow::Continue))
    }
}

fn decoded(text: &str) -> String {
    mutf7::decode(text).unwrap_or_else(|| text.to_owned())
}
