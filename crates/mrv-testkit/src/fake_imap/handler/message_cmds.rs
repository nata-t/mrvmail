//! FETCH, STORE, EXPUNGE, CLOSE, UNSELECT and CHECK on the selected mailbox
//! (RFC 3501 §6.4).
use std::io;

use imap_codec::imap_types::command::CommandBody;
use imap_codec::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName};
use imap_codec::imap_types::flag::{Flag, StoreResponse, StoreType};
use imap_codec::imap_types::sequence::SequenceSet;

use super::fetch::{fetch_line, item_names, sets_seen};
use super::mailbox_cmds::Reply;
use super::seqset::{resolve, seq};
use super::session::{Flow, SessionCtx};
use super::state::State;
use crate::fake_imap::model::{FakeMailbox, FakeMessage};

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
                ..
            } => self.fetch(sequence_set, macro_or_item_names, *uid),
            CommandBody::Store {
                sequence_set,
                kind,
                response,
                flags,
                uid,
                ..
            } => {
                let change = FlagChange {
                    kind: *kind,
                    flags,
                    answer: *response == StoreResponse::Answer,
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

    fn fetch(
        &self,
        set: &SequenceSet,
        names: &MacroOrMessageDataItemNames<'static>,
        uid: bool,
    ) -> Reply {
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        let mut names = item_names(names);
        let mark_seen = sets_seen(&names) && !read_only;
        if mark_seen && !names.contains(&MessageDataItemName::Flags) {
            names.push(MessageDataItemName::Flags);
        }
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&name)?;
            let mut lines = Vec::new();
            for index in resolve(mailbox, set, uid) {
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

    fn store(&self, set: &SequenceSet, change: &FlagChange<'_>, uid: bool) -> Reply {
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        if read_only {
            return Reply::tagged("NO mailbox is read-only");
        }
        let names = [MessageDataItemName::Flags];
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&name)?;
            let mut lines = Vec::new();
            for index in resolve(mailbox, set, uid) {
                if change.apply(&mut mailbox.messages[index]) {
                    mailbox.messages[index].modseq = mailbox.bump_modseq();
                }
                if change.answer {
                    lines.push(fetch_line(
                        seq(index),
                        &mailbox.messages[index],
                        &names,
                        uid,
                    ));
                }
            }
            Some(lines)
        });
        finish(lines, "STORE")
    }

    fn expunge(&self) -> Reply {
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        if read_only {
            return Reply::tagged("NO mailbox is read-only");
        }
        let expunged = self.daemon(|daemon| daemon.mailbox_mut(&name).map(FakeMailbox::expunge));
        let lines = expunged.map(|seqs| {
            seqs.iter()
                .map(|n| format!("* {n} EXPUNGE").into_bytes())
                .collect()
        });
        finish(lines, "EXPUNGE")
    }

    /// CLOSE expunges silently unless the mailbox is read-only (RFC 3501
    /// §6.4.2); UNSELECT (RFC 3691) never does.
    fn close(&mut self, expunge: bool) -> Reply {
        if let Some((name, false)) = self.selected().filter(|_| expunge) {
            self.daemon(|daemon| daemon.mailbox_mut(&name).map(FakeMailbox::expunge));
        }
        self.state = State::Authenticated;
        Reply::tagged(if expunge {
            "OK CLOSE completed"
        } else {
            "OK UNSELECT completed"
        })
    }
}

/// The FETCH lines, then the tagged OK; `NO` if the mailbox went away.
fn finish(lines: Option<Vec<Vec<u8>>>, command: &str) -> Reply {
    let Some(mut lines) = lines else {
        return Reply::tagged("NO mailbox no longer exists");
    };
    lines.push(format!("OK {command} completed").into_bytes());
    Reply(lines)
}

/// What a STORE does to each message's flags.
struct FlagChange<'a> {
    kind: StoreType,
    flags: &'a [Flag<'static>],
    answer: bool,
}

impl FlagChange<'_> {
    /// Applies the change; `true` if the flags changed.
    fn apply(&self, message: &mut FakeMessage) -> bool {
        let names: Vec<String> = self.flags.iter().map(ToString::to_string).collect();
        let before = message.flags.clone();
        match self.kind {
            StoreType::Add => {
                for flag in &names {
                    message.set_flag(flag);
                }
            }
            StoreType::Remove => {
                for flag in &names {
                    message.clear_flag(flag);
                }
            }
            StoreType::Replace => message.flags = names,
        }
        message.flags != before
    }
}
