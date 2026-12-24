//! SELECT, EXAMINE, CREATE, DELETE, RENAME, SUBSCRIBE, UNSUBSCRIBE and
//! STATUS (`IMAP_RFC3501_handler`, RFC 3501 §6.3).
use std::io;

use imap_codec::imap_types::command::{CommandBody, SelectParameter};
use imap_codec::imap_types::status::StatusDataItemName;

use super::names::{mailbox_name, quoted};
use super::session::{Flow, SessionCtx};
use super::state::State;
use crate::fake_imap::extensions::{condstore, qresync};
use crate::fake_imap::model::{FakeDaemon, FakeMailbox};

const FLAGS: &str = "\\Seen \\Answered \\Flagged \\Deleted \\Draft";

impl SessionCtx {
    /// Runs `body` if it's one of these commands; `None` otherwise.
    pub(crate) async fn mailbox_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        let reply = match body {
            CommandBody::Select {
                mailbox,
                parameters,
            } => self.select(&mailbox_name(mailbox), false, parameters),
            CommandBody::Examine {
                mailbox,
                parameters,
            } => self.select(&mailbox_name(mailbox), true, parameters),
            CommandBody::Create { mailbox } => self.change(
                |d| d.create_mailbox(&mailbox_name(mailbox)).map(drop),
                "CREATE",
            ),
            CommandBody::Delete { mailbox } => {
                self.change(|d| d.delete_mailbox(&mailbox_name(mailbox)), "DELETE")
            }
            CommandBody::Rename { from, to } => self.change(
                |d| d.rename_mailbox(&mailbox_name(from), &mailbox_name(to)),
                "RENAME",
            ),
            CommandBody::Subscribe { mailbox } => self.subscribe(&mailbox_name(mailbox), true),
            CommandBody::Unsubscribe { mailbox } => self.subscribe(&mailbox_name(mailbox), false),
            CommandBody::Status {
                mailbox,
                item_names,
            } => self.status(&mailbox_name(mailbox), item_names),
            _ => return Ok(None),
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }

    /// SELECT and EXAMINE. A failed select leaves no mailbox selected
    /// (RFC 3501 §6.3.1).
    fn select(&mut self, name: &str, read_only: bool, params: &[SelectParameter]) -> Reply {
        self.state = State::Authenticated;
        let condstore = self.has_capability("CONDSTORE") || self.has_capability("QRESYNC");
        let resync = self.is_enabled("QRESYNC");
        let omit_uidnext = self
            .options
            .faults
            .has(crate::fake_imap::Fault::OmitUidNext);
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox(name).filter(|m| m.is_selectable())?;
            let mut lines = select_lines(mailbox, omit_uidnext);
            if condstore {
                lines.push(condstore::highest_modseq_line(mailbox));
            }
            if resync {
                lines.extend(qresync::select_lines(mailbox, params));
            }
            Some((mailbox.name.clone(), lines))
        });
        let Some((name, mut lines)) = lines else {
            return Reply::tagged("NO no such mailbox");
        };
        let (code, command) = if read_only {
            ("READ-ONLY", "EXAMINE")
        } else {
            ("READ-WRITE", "SELECT")
        };
        self.state = State::Selected {
            mailbox: name,
            read_only,
        };
        lines.push(format!("OK [{code}] {command} completed"));
        Reply::lines(lines)
    }

    fn change<E: ToString>(
        &self,
        edit: impl FnOnce(&mut FakeDaemon) -> Result<(), E>,
        command: &str,
    ) -> Reply {
        match self.daemon(edit) {
            Ok(()) => Reply::tagged(&format!("OK {command} completed")),
            Err(error) => Reply::tagged(&format!("NO {}", error.to_string())),
        }
    }

    /// `SUBSCRIBE` needs the mailbox; `UNSUBSCRIBE` of an unknown name is
    /// fine, as in `Imapd.sys.mjs`.
    fn subscribe(&self, name: &str, subscribed: bool) -> Reply {
        let found =
            self.daemon(|daemon| daemon.mailbox_mut(name).map(|m| m.subscribed = subscribed));
        match (found, subscribed) {
            (None, true) => Reply::tagged("NO error in subscribing"),
            (_, true) => Reply::tagged("OK SUBSCRIBE completed"),
            (_, false) => Reply::tagged("OK UNSUBSCRIBE completed"),
        }
    }

    fn status(&self, name: &str, items: &[StatusDataItemName]) -> Reply {
        let line = self.daemon(|daemon| {
            let mailbox = daemon.mailbox(name)?;
            Some(mailbox.is_selectable().then(|| status_line(mailbox, items)))
        });
        match line {
            None => Reply::tagged("NO no such mailbox exists"),
            Some(None) => Reply::tagged("NO STATUS not allowed on Noselect folder"),
            Some(Some(line)) => Reply::lines(vec![line, "OK STATUS completed".to_owned()]),
        }
    }
}

/// Response lines without their CRLF; the last one gets the tag, the others
/// are sent as they are. Bytes, because a FETCH line can carry a literal.
pub(crate) struct Reply(pub(crate) Vec<Vec<u8>>);

impl Reply {
    pub(crate) fn tagged(text: &str) -> Self {
        Self(vec![text.as_bytes().to_vec()])
    }

    pub(crate) fn lines(lines: Vec<String>) -> Self {
        Self(lines.into_iter().map(String::into_bytes).collect())
    }
}

fn select_lines(mailbox: &FakeMailbox, omit_uidnext: bool) -> Vec<String> {
    let mut lines = vec![
        format!("* FLAGS ({FLAGS})"),
        format!("* {} EXISTS", mailbox.messages.len()),
        "* 0 RECENT".to_owned(),
    ];
    if let Some(seq) = mailbox.first_unseen() {
        lines.push(format!("* OK [UNSEEN {seq}]"));
    }
    lines.push(format!("* OK [PERMANENTFLAGS ({FLAGS} \\*)]"));
    if !omit_uidnext {
        lines.push(format!("* OK [UIDNEXT {}]", mailbox.uid_next));
    }
    lines.push(format!("* OK [UIDVALIDITY {}]", mailbox.uid_validity));
    lines
}

fn status_line(mailbox: &FakeMailbox, items: &[StatusDataItemName]) -> String {
    let names: Vec<String> = items
        .iter()
        .map(|item| {
            match item {
                StatusDataItemName::Messages => "MESSAGES",
                StatusDataItemName::Recent => "RECENT",
                StatusDataItemName::UidNext => "UIDNEXT",
                StatusDataItemName::UidValidity => "UIDVALIDITY",
                StatusDataItemName::Unseen => "UNSEEN",
                StatusDataItemName::HighestModSeq => "HIGHESTMODSEQ",
                _ => "",
            }
            .to_owned()
        })
        .collect();
    status_line_named(mailbox, &names)
}

/// A `* STATUS` line for the item names as written (`MESSAGES`, `UNSEEN`,
/// …); unknown names are left out. Shared with LIST-STATUS.
pub(crate) fn status_line_named(mailbox: &FakeMailbox, items: &[String]) -> String {
    let parts: Vec<String> = items
        .iter()
        .filter_map(|item| match item.as_str() {
            "MESSAGES" => Some(format!("MESSAGES {}", mailbox.messages.len())),
            "RECENT" => Some("RECENT 0".to_owned()),
            "UIDNEXT" => Some(format!("UIDNEXT {}", mailbox.uid_next)),
            "UIDVALIDITY" => Some(format!("UIDVALIDITY {}", mailbox.uid_validity)),
            "UNSEEN" => Some(format!("UNSEEN {}", mailbox.unseen_count())),
            "HIGHESTMODSEQ" => Some(format!("HIGHESTMODSEQ {}", mailbox.highest_modseq)),
            _ => None,
        })
        .collect();
    format!("* STATUS {} ({})", quoted(&mailbox.name), parts.join(" "))
}
