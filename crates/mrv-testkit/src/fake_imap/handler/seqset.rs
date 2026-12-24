//! Which messages a sequence set names, by sequence number or by UID.
use std::num::NonZeroU32;

use imap_codec::imap_types::sequence::{SeqOrUid, Sequence, SequenceSet};

use crate::fake_imap::model::FakeMailbox;

/// Indexes into `mailbox.messages`, in mailbox order. Membership is tested
/// per message, so `1:4294967295` costs no more than `1:*`.
pub(crate) fn resolve(mailbox: &FakeMailbox, set: &SequenceSet, uid: bool) -> Vec<usize> {
    let largest = if uid {
        mailbox.messages.last().map_or(0, |m| m.uid)
    } else {
        u32::try_from(mailbox.messages.len()).unwrap_or(u32::MAX)
    };
    let Some(largest) = NonZeroU32::new(largest) else {
        return Vec::new();
    };
    (0..mailbox.messages.len())
        .filter(|&index| {
            let value = if uid {
                mailbox.messages[index].uid
            } else {
                seq(index)
            };
            set.0
                .as_ref()
                .iter()
                .any(|sequence| contains(sequence, value, largest))
        })
        .collect()
}

/// RFC 3501 §9: `a:b` is the same range as `b:a`, and `*` is the largest
/// number in use.
fn contains(sequence: &Sequence, value: u32, largest: NonZeroU32) -> bool {
    let expand = |bound: &SeqOrUid| bound.expand(largest).get();
    match sequence {
        Sequence::Single(single) => expand(single) == value,
        Sequence::Range(from, to) => {
            let (from, to) = (expand(from), expand(to));
            (from.min(to)..=from.max(to)).contains(&value)
        }
    }
}

/// The sequence number of the message at `index`.
pub(crate) fn seq(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}
