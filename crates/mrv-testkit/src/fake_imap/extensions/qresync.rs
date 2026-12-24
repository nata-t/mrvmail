//! QRESYNC (RFC 7162 §3.2): `SELECT … (QRESYNC (…))` replays what changed,
//! `VANISHED` replaces `EXPUNGE`, and `UID FETCH … (CHANGEDSINCE n VANISHED)`
//! lists the UIDs gone since `n`. The base handlers call these helpers
//! once the client has enabled QRESYNC.
use imap_codec::imap_types::command::{FetchModifier, SelectParameter};

use super::announce_only;
use super::condstore::sequence_set;
use crate::fake_imap::model::FakeMailbox;

announce_only!(
    /// Announces `QRESYNC`; it implies CONDSTORE (§3.2.3).
    QResync,
    "QRESYNC"
);

/// Whether a FETCH asked for `VANISHED` (§3.2.6).
pub(crate) fn wants_vanished(modifiers: &[FetchModifier]) -> bool {
    modifiers.contains(&FetchModifier::Vanished)
}

/// `* VANISHED (EARLIER) uids` for what was removed after `since`; `None`
/// when nothing was.
pub(crate) fn vanished_line(mailbox: &FakeMailbox, since: u64, earlier: bool) -> Option<String> {
    let uids = mailbox.vanished_since(since);
    if uids.is_empty() {
        return None;
    }
    let marker = if earlier { "(EARLIER) " } else { "" };
    Some(format!("* VANISHED {marker}{}", sequence_set(&uids)))
}

/// `* VANISHED uids` for an EXPUNGE that just happened (§3.2.10).
pub(crate) fn vanished_now(removed: &[(u32, u32)]) -> Vec<String> {
    if removed.is_empty() {
        return Vec::new();
    }
    let uids: Vec<u32> = removed.iter().map(|(_, uid)| *uid).collect();
    vec![format!("* VANISHED {}", sequence_set(&uids))]
}

// ANCHOR: qresync_select
/// What a `SELECT (QRESYNC (uidvalidity modseq …))` adds after the usual
/// lines (§3.2.5.1): the UIDs expunged since `modseq`, then a FETCH with
/// FLAGS and MODSEQ for every message changed since. Nothing when the
/// UIDVALIDITY doesn't match: the client has to start over anyway.
pub(crate) fn select_lines(mailbox: &FakeMailbox, params: &[SelectParameter]) -> Vec<String> {
    let Some((uid_validity, modseq)) = params.iter().find_map(|p| match p {
        SelectParameter::QResync {
            uid_validity,
            mod_sequence_value,
            ..
        } => Some((uid_validity.get(), mod_sequence_value.get())),
        SelectParameter::CondStore => None,
    }) else {
        return Vec::new();
    };
    if uid_validity != mailbox.uid_validity {
        return Vec::new();
    }
    let mut lines: Vec<String> = vanished_line(mailbox, modseq, true).into_iter().collect();
    for (index, message) in mailbox.messages.iter().enumerate() {
        if message.modseq > modseq {
            lines.push(format!(
                "* {} FETCH (UID {} FLAGS ({}) MODSEQ ({}))",
                index + 1,
                message.uid,
                message.flags.join(" "),
                message.modseq
            ));
        }
    }
    lines
}
// ANCHOR_END: qresync_select
