//! CONDSTORE (RFC 7162 §3.1): `HIGHESTMODSEQ` on SELECT, `MODSEQ` in
//! FETCH, `CHANGEDSINCE` and `UNCHANGEDSINCE`. Thunderbird's fake server
//! has none of this, so it follows the RFC. The base handlers call these
//! helpers when the server announces the capability.
use imap_codec::imap_types::command::{FetchModifier, StoreModifier};

use super::announce_only;
use crate::fake_imap::model::FakeMailbox;

announce_only!(
    /// Announces `CONDSTORE`.
    CondStore,
    "CONDSTORE"
);

/// `* OK [HIGHESTMODSEQ n]` for a selected mailbox (§3.1.2.1).
pub(crate) fn highest_modseq_line(mailbox: &FakeMailbox) -> String {
    format!(
        "* OK [HIGHESTMODSEQ {}] Highest mailbox mod-sequence",
        mailbox.highest_modseq
    )
}

/// The `CHANGEDSINCE` value of a FETCH, if given (§3.1.4.1).
pub(crate) fn changed_since(modifiers: &[FetchModifier]) -> Option<u64> {
    modifiers.iter().find_map(|m| match m {
        FetchModifier::ChangedSince(since) => Some(since.get()),
        FetchModifier::Vanished => None,
    })
}

/// The `UNCHANGEDSINCE` value of a STORE, if given (§3.1.3).
pub(crate) fn unchanged_since(modifiers: &[StoreModifier]) -> Option<u64> {
    modifiers
        .iter()
        .map(|StoreModifier::UnchangedSince(since)| *since)
        .next()
}

/// The tagged end of a STORE: `[MODIFIED set]` names the messages left
/// alone because they changed after `UNCHANGEDSINCE` (§3.1.3).
pub(crate) fn store_done(modified: &[u32]) -> String {
    if modified.is_empty() {
        return "OK STORE completed".to_owned();
    }
    format!(
        "OK [MODIFIED {}] Conditional STORE failed",
        sequence_set(modified)
    )
}

/// `1,3:5` for a sorted list of numbers.
pub(crate) fn sequence_set(numbers: &[u32]) -> String {
    let mut sorted = numbers.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for n in sorted {
        match ranges.last_mut() {
            Some((_, end)) if *end + 1 == n => *end = n,
            _ => ranges.push((n, n)),
        }
    }
    ranges
        .iter()
        .map(|(a, b)| {
            if a == b {
                a.to_string()
            } else {
                format!("{a}:{b}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}
