//! LIST-EXTENDED (RFC 5258; `IMAP_RFC5258_extension`): the `SUBSCRIBED`
//! selection option and the `SUBSCRIBED` and `SPECIAL-USE` return options,
//! plus LIST-STATUS (RFC 5819) when asked for. `imap-types` has no command
//! for them, so the raw line is read here.
use std::io;

use imap_codec::imap_types::command::Command;

use super::ImapExtension;
use super::raw_args::arguments;
use crate::fake_imap::handler::{ListRequest, list_lines, status_lines_for};
use crate::fake_imap::{Flow, SessionCtx, mutf7};

#[derive(Default)]
pub struct ListExtended {
    /// Also advertise LIST-STATUS and answer `RETURN (STATUS (…))`.
    list_status: bool,
}

impl ListExtended {
    /// LIST-EXTENDED with LIST-STATUS, as Dovecot offers both.
    #[must_use]
    pub fn with_status() -> Self {
        Self { list_status: true }
    }
}

#[async_trait::async_trait]
impl ImapExtension for ListExtended {
    fn capabilities(&self) -> Vec<String> {
        let mut names = vec!["LIST-EXTENDED".to_owned()];
        if self.list_status {
            names.push("LIST-STATUS".to_owned());
        }
        names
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
        let parsed = match parse_list(line) {
            Parsed::NotList => return Ok(None),
            Parsed::Bad => {
                ctx.tagged(tag, "BAD LIST needs a reference and a pattern")
                    .await?;
                return Ok(Some(Flow::Continue));
            }
            Parsed::List(parsed) => parsed,
        };
        let status_items = self.list_status.then(|| status_items(line)).flatten();
        let request = ListRequest {
            verb: "LIST",
            reference: &parsed.reference,
            pattern: &parsed.pattern,
            subscribed_only: parsed.subscribed_only,
            mark_subscribed: parsed.mark_subscribed,
            children: ctx.has_capability("CHILDREN"),
        };
        let lines = ctx.daemon(|daemon| {
            let mut lines = list_lines(daemon, &request);
            if let Some(items) = &status_items {
                lines.extend(status_lines_for(daemon, &request, items));
            }
            lines
        });
        for line in lines {
            ctx.send(&line).await?;
        }
        ctx.tagged(tag, "OK LIST completed").await?;
        Ok(Some(Flow::Continue))
    }
}

/// A LIST-EXTENDED line taken apart.
struct ParsedList {
    reference: String,
    pattern: String,
    subscribed_only: bool,
    mark_subscribed: bool,
}

enum Parsed {
    NotList,
    Bad,
    List(ParsedList),
}

/// `LIST [(SUBSCRIBED)] reference pattern [RETURN (…)]`.
fn parse_list(line: &str) -> Parsed {
    let args = arguments(line);
    if !args
        .get(1)
        .is_some_and(|verb| verb.eq_ignore_ascii_case("LIST"))
    {
        return Parsed::NotList;
    }
    let mut rest = &args[2..];
    let subscribed_only = rest.first().is_some_and(|first| {
        line.contains(&format!("LIST ({first})")) && first.eq_ignore_ascii_case("SUBSCRIBED")
    });
    if subscribed_only {
        rest = &rest[1..];
    }
    let [reference, pattern, tail @ ..] = rest else {
        return Parsed::Bad;
    };
    let mark_subscribed = tail.windows(2).any(|w| {
        w[0].eq_ignore_ascii_case("RETURN") && w[1].to_ascii_uppercase().contains("SUBSCRIBED")
    });
    Parsed::List(ParsedList {
        reference: decoded(reference),
        pattern: decoded(pattern),
        subscribed_only,
        mark_subscribed,
    })
}

/// The item names inside `RETURN (… STATUS (MESSAGES UNSEEN …))`, if any
/// (RFC 5819 §2).
fn status_items(line: &str) -> Option<Vec<String>> {
    let upper = line.to_ascii_uppercase();
    let start = upper.find("STATUS (")? + "STATUS (".len();
    let end = start + upper[start..].find(')')?;
    Some(
        upper[start..end]
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
    )
}

fn decoded(text: &str) -> String {
    mutf7::decode(text).unwrap_or_else(|| text.to_owned())
}
