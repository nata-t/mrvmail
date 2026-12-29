//! Opening a mailbox and reading what the server says about it
//! (RFC 9051 §6.3.2, RFC 7162 §3.1.2 and §3.2.5). The QRESYNC-only parts of
//! the reply, `VANISHED` and the flag `FETCH`es, are read in `qresync/`.
use std::num::{NonZeroU32, NonZeroU64};

use imap_next::imap_types::command::{CommandBody, SelectParameter};
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::{Code, Data};
use imap_next::imap_types::sequence::SequenceSet;
use mrv_types::{SelectInfo, SelectMode};

use crate::connection::Completed;
use crate::{ImapConnection, ImapError};

// ANCHOR: select_mailbox
/// `SELECT`s `path` the way `mode` asks and collects `UIDVALIDITY`,
/// `UIDNEXT`, `HIGHESTMODSEQ` (or `NOMODSEQ`) and `EXISTS`. A missing
/// `[UIDNEXT]` leaves `uid_next` at `None` for the caller to keep its own
/// (`nsImapMailFolder::UpdateImapMailboxInfo`).
///
/// # Errors
///
/// [`ImapError::No`] when the mailbox can't be opened; [`ImapError::Protocol`]
/// when the reply lacks `UIDVALIDITY`.
pub async fn select_mailbox(
    conn: &mut ImapConnection,
    path: &str,
    mode: &SelectMode,
) -> Result<SelectInfo, ImapError> {
    let mailbox = Mailbox::try_from(path.to_owned())
        .map_err(|_| ImapError::protocol(format!("bad mailbox name {path:?}")))?;
    let command = CommandBody::Select {
        mailbox,
        parameters: parameters(mode)?,
    };
    let completed = conn.execute_ok(command).await?;
    select_info(&completed, path)
}
// ANCHOR_END: select_mailbox

fn parameters(mode: &SelectMode) -> Result<Vec<SelectParameter>, ImapError> {
    Ok(match mode {
        SelectMode::Plain => Vec::new(),
        SelectMode::Condstore => vec![SelectParameter::CondStore],
        SelectMode::Qresync {
            uid_validity,
            modseq,
            known_uids,
        } => {
            let known = if known_uids.is_empty() {
                None
            } else {
                Some(sequence_set(&known_uids.to_sequence_set())?)
            };
            vec![SelectParameter::QResync {
                uid_validity: NonZeroU32::new(*uid_validity)
                    .ok_or_else(|| ImapError::protocol("UIDVALIDITY 0"))?,
                mod_sequence_value: NonZeroU64::new(*modseq)
                    .ok_or_else(|| ImapError::protocol("MODSEQ 0"))?,
                known_uids: known,
                seq_match_data: None,
            }]
        }
    })
}

fn sequence_set(text: &str) -> Result<SequenceSet, ImapError> {
    SequenceSet::try_from(text).map_err(|_| ImapError::protocol(format!("bad UID set {text}")))
}

/// The codes and counts of a `SELECT` reply.
pub(crate) fn select_info(completed: &Completed, path: &str) -> Result<SelectInfo, ImapError> {
    let mut info = SelectInfo::default();
    let mut uid_validity = None;
    let codes = completed
        .untagged
        .iter()
        .chain(std::iter::once(&completed.status))
        .filter_map(|status| status.code.as_ref());
    for code in codes {
        match code {
            Code::UidValidity(value) => uid_validity = Some(value.get()),
            Code::UidNext(value) => info.uid_next = Some(value.get()),
            Code::HighestModSeq(value) => info.highest_modseq = Some(value.get()),
            Code::NoModSeq => {
                info.highest_modseq = None;
                info.no_modseq = true;
            }
            _ => {}
        }
    }
    for data in &completed.data {
        if let Data::Exists(count) = data {
            info.exists = *count;
        }
    }
    info.uid_validity = uid_validity
        .ok_or_else(|| ImapError::protocol(format!("SELECT {path}: no UIDVALIDITY")))?;
    crate::qresync::resync_results(completed, &mut info);
    Ok(info)
}
