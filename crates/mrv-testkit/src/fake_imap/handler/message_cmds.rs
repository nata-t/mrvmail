//! FETCH, CLOSE, UNSELECT and CHECK on the selected mailbox (RFC 3501
//! §6.4); STORE and EXPUNGE sit in `store_cmds.rs`. CONDSTORE and QRESYNC
//! (RFC 7162) change what FETCH says when the server announces them.
use std::io;

use imap_codec::imap_types::command::{CommandBody, FetchModifier};
use imap_codec::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName};
use imap_codec::imap_types::flag::StoreResponse;
use imap_codec::imap_types::sequence::SequenceSet;

use super::fetch::{fetch_line, item_names, sets_seen};
use super::mailbox_cmds::Reply;
use super::seqset::{resolve, seq};
use super::session::{Flow, SessionCtx};
use super::state::State;
use super::store_cmds::FlagChange;
use crate::fake_imap::extensions::{condstore, qresync};
use crate::fake_imap::model::FakeMailbox;

impl SessionCtx {
    /// Runs `body` if it's one of these commands; `None` otherwise.
    pub(crate) async fn message_command(
        &mut self,
        tag: &str,
        body: &CommandBody<'static>,
    ) -> io::Result<Option<Flow>> {
        let reply = match body {
            CommandBody::Fetch {
                sequence_set,
                macro_or_item_names,
                uid,
                modifiers,
            } => self.fetch(&FetchRequest {
                set: sequence_set,
                names: macro_or_item_names,
                uid: *uid,
                modifiers,
            }),
            CommandBody::Store {
                sequence_set,
                kind,
                response,
                flags,
                uid,
                modifiers,
            } => {
                let change = FlagChange {
                    kind: *kind,
                    flags,
                    answer: *response == StoreResponse::Answer,
                    unchanged_since: condstore::unchanged_since(modifiers),
                };
                self.store(sequence_set, &change, *uid)
            }
            CommandBody::Expunge => self.expunge(),
            CommandBody::Close => self.close(true),
            CommandBody::Unselect => self.close(false),
            CommandBody::Check => Reply::tagged("OK CHECK completed"),
            _ => return Ok(None),
        };
        self.reply(tag, reply).await?;
        Ok(Some(Flow::Continue))
    }

    /// The selected mailbox and whether it was opened with EXAMINE.
    pub(crate) fn selected(&self) -> Option<(String, bool)> {
        match &self.state {
            State::Selected { mailbox, read_only } => Some((mailbox.clone(), *read_only)),
            _ => None,
        }
    }

    /// Whether FETCH lines carry `MODSEQ`: CONDSTORE or QRESYNC enabled.
    pub(crate) fn reports_modseq(&self) -> bool {
        self.is_enabled("CONDSTORE") || self.is_enabled("QRESYNC")
    }

    fn fetch(&self, request: &FetchRequest<'_>) -> Reply {
        let (set, uid, modifiers) = (request.set, request.uid, request.modifiers);
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        let mut names = item_names(request.names);
        let mark_seen = sets_seen(&names) && !read_only;
        if mark_seen && !names.contains(&MessageDataItemName::Flags) {
            names.push(MessageDataItemName::Flags);
        }
        let since = condstore::changed_since(modifiers);
        let modseq = since.is_some() || self.reports_modseq();
        if modseq && !names.contains(&MessageDataItemName::ModSeq) {
            names.push(MessageDataItemName::ModSeq);
        }
        let vanished = qresync::wants_vanished(modifiers) && self.is_enabled("QRESYNC");
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&name)?;
            let mut lines = vanished_first(mailbox, since.filter(|_| vanished));
            for index in resolve(mailbox, set, uid) {
                if since.is_some_and(|s| mailbox.messages[index].modseq <= s) {
                    continue;
                }
                if mark_seen && mailbox.messages[index].set_flag("\\Seen") {
                    mailbox.messages[index].modseq = mailbox.bump_modseq();
                }
                lines.push(fetch_line(
                    seq(index),
                    &mailbox.messages[index],
                    &names,
                    uid,
                ));
            }
            Some(lines)
        });
        finish(lines, "FETCH")
    }
}

/// One FETCH as parsed.
struct FetchRequest<'a> {
    set: &'a SequenceSet,
    names: &'a MacroOrMessageDataItemNames<'static>,
    uid: bool,
    modifiers: &'a [FetchModifier],
}

/// `* VANISHED (EARLIER) …` before the FETCH lines, when asked (RFC 7162 §3.2.6).
fn vanished_first(mailbox: &FakeMailbox, since: Option<u64>) -> Vec<Vec<u8>> {
    since
        .and_then(|s| qresync::vanished_line(mailbox, s, true))
        .map(String::into_bytes)
        .into_iter()
        .collect()
}

/// The FETCH lines, then the tagged OK; `NO` if the mailbox went away.
pub(crate) fn finish(lines: Option<Vec<Vec<u8>>>, command: &str) -> Reply {
    let Some(mut lines) = lines else {
        return Reply::tagged("NO mailbox no longer exists");
    };
    lines.push(format!("OK {command} completed").into_bytes());
    Reply(lines)
}
