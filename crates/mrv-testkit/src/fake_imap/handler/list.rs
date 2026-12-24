//! LIST and LSUB (RFC 3501 §6.3.8–9; `_LIST` and `LSUB` in `Imapd.sys.mjs`).
use std::io;

use imap_codec::imap_types::command::CommandBody;

use super::mailbox_cmds::Reply;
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
                self.daemon(|daemon| list(daemon, &reference, &pattern))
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

fn list(daemon: &FakeDaemon, reference: &str, pattern: &str) -> Reply {
    let delimiter = daemon.delimiter;
    // RFC 3501 §6.3.8: an empty pattern asks for the delimiter only.
    if pattern.is_empty() {
        let line = format!("* LIST (\\Noselect) \"{delimiter}\" \"\"");
        return Reply::lines(vec![line, "OK LIST completed".to_owned()]);
    }
    let pattern = full_pattern(daemon, reference, pattern);
    let mut lines: Vec<String> = daemon
        .mailboxes
        .values()
        .filter(|m| !m.has_attribute("\\NonExistent") && matches(&pattern, &m.name, delimiter))
        .map(|m| {
            format!(
                "* LIST ({}) \"{delimiter}\" {}",
                m.attributes.join(" "),
                quoted(&m.name)
            )
        })
        .collect();
    lines.push("OK LIST completed".to_owned());
    Reply::lines(lines)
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
