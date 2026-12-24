//! LIST and LSUB (RFC 3501 §6.3.8–9; `_LIST` and `LSUB` in `Imapd.sys.mjs`).
use std::io;

use imap_codec::imap_types::command::CommandBody;

use super::mailbox_cmds::Reply;
use super::mailbox_cmds::status_line_named;
use super::names::{mailbox_name, matches, pattern_text, quoted};
use super::session::{Flow, SessionCtx};
use crate::fake_imap::model::FakeDaemon;

impl SessionCtx {
    /// Runs `body` if it's LIST or LSUB; `None` otherwise.
    pub(crate) async fn list_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        let reply = match body {
            CommandBody::List {
                reference,
                mailbox_wildcard,
            } => {
                let (reference, pattern) =
                    (mailbox_name(reference), pattern_text(mailbox_wildcard));
                let children = self.has_capability("CHILDREN");
                self.daemon(|daemon| list(daemon, &reference, &pattern, children))
            }
            CommandBody::Lsub {
                reference,
                mailbox_wildcard,
            } => {
                let (reference, pattern) =
                    (mailbox_name(reference), pattern_text(mailbox_wildcard));
                self.daemon(|daemon| lsub(daemon, &reference, &pattern))
            }
            _ => return Ok(None),
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }
}

/// The full pattern: reference and pattern joined, INBOX in its canonical case.
fn full_pattern(daemon: &FakeDaemon, reference: &str, pattern: &str) -> String {
    daemon.canonical(&format!("{reference}{pattern}"))
}

fn list(daemon: &FakeDaemon, reference: &str, pattern: &str, children: bool) -> Reply {
    let delimiter = daemon.delimiter;
    // RFC 3501 §6.3.8: an empty pattern asks for the delimiter only.
    if pattern.is_empty() {
        let line = format!("* LIST (\\Noselect) \"{delimiter}\" \"\"");
        return Reply::lines(vec![line, "OK LIST completed".to_owned()]);
    }
    let request = ListRequest {
        verb: "LIST",
        reference,
        pattern,
        subscribed_only: false,
        mark_subscribed: false,
        children,
    };
    let mut lines = list_lines(daemon, &request);
    lines.push("OK LIST completed".to_owned());
    Reply::lines(lines)
}

/// One LIST-like listing: plain LIST, LIST-EXTENDED or XLIST.
pub(crate) struct ListRequest<'a> {
    pub(crate) verb: &'a str,
    pub(crate) reference: &'a str,
    pub(crate) pattern: &'a str,
    /// The `SUBSCRIBED` selection option (RFC 5258 §3.1): only subscribed
    /// names, also those with no mailbox (`\NonExistent`).
    pub(crate) subscribed_only: bool,
    /// `RETURN (SUBSCRIBED)`: add `\Subscribed` to subscribed ones.
    pub(crate) mark_subscribed: bool,
    /// CHILDREN (RFC 3348): add `\HasChildren` or `\HasNoChildren`.
    pub(crate) children: bool,
}

/// The `* LIST` lines for `request`.
pub(crate) fn list_lines(daemon: &FakeDaemon, request: &ListRequest<'_>) -> Vec<String> {
    let delimiter = daemon.delimiter;
    let pattern = full_pattern(daemon, request.reference, request.pattern);
    daemon
        .mailboxes
        .values()
        .filter(|m| matches(&pattern, &m.name, delimiter))
        .filter(|m| {
            if request.subscribed_only {
                m.subscribed
            } else {
                !m.has_attribute("\\NonExistent")
            }
        })
        .map(|m| {
            let mut attributes = m.attributes.clone();
            if m.has_attribute("\\NonExistent") && !m.has_attribute("\\Noselect") {
                attributes.push("\\Noselect".to_owned());
            }
            if (request.mark_subscribed || request.subscribed_only) && m.subscribed {
                attributes.push("\\Subscribed".to_owned());
            }
            if request.children && !m.has_attribute("\\Noinferiors") {
                attributes.push(children_attribute(daemon.has_children(&m.name)));
            }
            format!(
                "* {} ({}) \"{delimiter}\" {}",
                request.verb,
                attributes.join(" "),
                quoted(&m.name)
            )
        })
        .collect()
}

/// Subscribed names, also those with no mailbox left; LSUB attributes are
/// always empty, as in `Imapd.sys.mjs`.
fn lsub(daemon: &FakeDaemon, reference: &str, pattern: &str) -> Reply {
    let delimiter = daemon.delimiter;
    let pattern = full_pattern(daemon, reference, pattern);
    let mut lines: Vec<String> = daemon
        .mailboxes
        .values()
        .filter(|m| m.subscribed && matches(&pattern, &m.name, delimiter))
        .map(|m| format!("* LSUB () \"{delimiter}\" {}", quoted(&m.name)))
        .collect();
    lines.push("OK LSUB completed".to_owned());
    Reply::lines(lines)
}

/// RFC 5819: a `* STATUS` line for every selectable mailbox the listing
/// named. `\\Noselect` mailboxes get none, as the RFC says.
pub(crate) fn status_lines_for(
    daemon: &FakeDaemon,
    request: &ListRequest<'_>,
    items: &[String],
) -> Vec<String> {
    let delimiter = daemon.delimiter;
    let pattern = full_pattern(daemon, request.reference, request.pattern);
    daemon
        .mailboxes
        .values()
        .filter(|m| matches(&pattern, &m.name, delimiter) && m.is_selectable())
        .filter(|m| !request.subscribed_only || m.subscribed)
        .map(|m| status_line_named(m, items))
        .collect()
}

/// RFC 3348 §3: whether the mailbox has inferiors now.
fn children_attribute(has_children: bool) -> String {
    if has_children {
        "\\HasChildren"
    } else {
        "\\HasNoChildren"
    }
    .to_owned()
}
