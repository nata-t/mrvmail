//! STORE, EXPUNGE, CLOSE and UNSELECT (RFC 3501 §6.4.3, §6.4.6), with
//! `UNCHANGEDSINCE` and `VANISHED` from RFC 7162 when the server has them.
use imap_codec::imap_types::fetch::MessageDataItemName;
use imap_codec::imap_types::flag::{Flag, StoreType};
use imap_codec::imap_types::sequence::SequenceSet;

use super::fetch::fetch_line;
use super::mailbox_cmds::Reply;
use super::message_cmds::finish;
use super::seqset::{resolve, seq};
use super::session::SessionCtx;
use super::state::State;
use crate::fake_imap::extensions::{condstore, qresync};
use crate::fake_imap::model::{FakeMailbox, FakeMessage};

impl SessionCtx {
    pub(crate) fn store(&self, set: &SequenceSet, change: &FlagChange<'_>, uid: bool) -> Reply {
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        if read_only {
            return Reply::tagged("NO mailbox is read-only");
        }
        let names = self.store_items(change);
        let outcome = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&name)?;
            let (mut lines, mut modified) = (Vec::new(), Vec::new());
            for index in resolve(mailbox, set, uid) {
                let message = &mailbox.messages[index];
                if change
                    .unchanged_since
                    .is_some_and(|since| message.modseq > since)
                {
                    modified.push(if uid { message.uid } else { seq(index) });
                    continue;
                }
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
            Some((lines, modified))
        });
        let Some((mut lines, modified)) = outcome else {
            return Reply::tagged("NO mailbox no longer exists");
        };
        lines.push(condstore::store_done(&modified).into_bytes());
        Reply(lines)
    }

    /// What a STORE's FETCH replies carry: FLAGS, plus MODSEQ under CONDSTORE.
    fn store_items(&self, change: &FlagChange<'_>) -> Vec<MessageDataItemName<'static>> {
        let mut names = vec![MessageDataItemName::Flags];
        if change.unchanged_since.is_some() || self.reports_modseq() {
            names.push(MessageDataItemName::ModSeq);
        }
        names
    }

    pub(crate) fn expunge(&self) -> Reply {
        let Some((name, read_only)) = self.selected() else {
            return Reply::tagged("BAD no mailbox selected");
        };
        if read_only {
            return Reply::tagged("NO mailbox is read-only");
        }
        let resync = self.is_enabled("QRESYNC");
        let lines = self.daemon(|daemon| {
            let mailbox = daemon.mailbox_mut(&name)?;
            let removed = mailbox.remove_deleted();
            Some(expunge_lines(&removed, resync))
        });
        finish(lines, "EXPUNGE")
    }

    /// CLOSE expunges silently unless the mailbox is read-only (RFC 3501
    /// §6.4.2); UNSELECT (RFC 3691) never does.
    pub(crate) fn close(&mut self, expunge: bool) -> Reply {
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

/// `* n EXPUNGE` per message, or one `* VANISHED` line with QRESYNC on
/// (RFC 7162 §3.2.10).
pub(crate) fn expunge_lines(removed: &[(u32, u32)], resync: bool) -> Vec<Vec<u8>> {
    if resync {
        return qresync::vanished_now(removed)
            .into_iter()
            .map(String::into_bytes)
            .collect();
    }
    removed
        .iter()
        .map(|(n, _)| format!("* {n} EXPUNGE").into_bytes())
        .collect()
}

/// What a STORE does to each message's flags.
pub(crate) struct FlagChange<'a> {
    pub(crate) kind: StoreType,
    pub(crate) flags: &'a [Flag<'static>],
    pub(crate) answer: bool,
    /// `UNCHANGEDSINCE n`: skip messages changed after `n` (RFC 7162 §3.1.3).
    pub(crate) unchanged_since: Option<u64>,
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
