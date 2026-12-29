//! Download groups (`nsAutoSyncState::GetNextGroupOfMessages`): the next
//! messages in the queue up to a byte limit, one at a time if a message is
//! larger than the limit, with the retry rule of `TryCurrentGroupAgain`.
use mrv_types::MessageId;

use super::Candidate;

/// How often a failed group is tried before it is skipped
/// (`kGroupRetryCount`).
pub const GROUP_RETRY_COUNT: u32 = 3;

/// The default group size: 2 MB (`kDefaultGroupSize`).
pub const DEFAULT_GROUP_BYTES: u64 = 2_000 * 1_024;

/// One group to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub messages: Vec<MessageId>,
    pub bytes: u64,
}

/// Sorted candidates with a cursor, as `mDownloadQ` and `mOffset`.
#[derive(Debug, Clone, Default)]
pub struct Queue {
    candidates: Vec<Candidate>,
    offset: usize,
    last_offset: usize,
    retries: u32,
}

impl Queue {
    #[must_use]
    pub fn new(candidates: Vec<Candidate>) -> Self {
        Self {
            candidates,
            offset: 0,
            last_offset: 0,
            retries: 0,
        }
    }

    /// Messages not yet handed out.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.candidates.len().saturating_sub(self.offset)
    }

    // ANCHOR: retry_current
    /// The last group failed: hand it out again, up to [`GROUP_RETRY_COUNT`]
    /// times (`TryCurrentGroupAgain`); after that it stays skipped and
    /// `false` comes back.
    pub fn retry_current(&mut self) -> bool {
        self.retries += 1;
        if self.retries > GROUP_RETRY_COUNT {
            self.retries = 0;
            return false;
        }
        self.offset = self.last_offset;
        true
    }
    // ANCHOR_END: retry_current
}

// ANCHOR: next_group
/// The next group: candidates from the cursor on, skipping those already
/// downloaded or deleted (`skip` says which), until adding one would pass
/// `limit`. A single message at or above the limit goes alone. `None` when
/// the queue is spent.
pub fn next_group(
    queue: &mut Queue,
    limit: u64,
    skip: &dyn Fn(&Candidate) -> bool,
) -> Option<Group> {
    let mut group = Group {
        messages: Vec::new(),
        bytes: 0,
    };
    let start = queue.offset;
    let mut index = start;
    while index < queue.candidates.len() {
        let candidate = &queue.candidates[index];
        if skip(candidate) || candidate.size == 0 {
            index += 1;
            continue;
        }
        if group.messages.is_empty() && candidate.size >= limit {
            group.messages.push(candidate.message);
            group.bytes = candidate.size;
            index += 1;
            break;
        }
        if group.bytes + candidate.size > limit {
            break;
        }
        group.messages.push(candidate.message);
        group.bytes += candidate.size;
        index += 1;
    }
    queue.last_offset = start;
    queue.offset = index;
    (!group.messages.is_empty()).then_some(group)
}
// ANCHOR_END: next_group

#[cfg(test)]
mod tests {
    use mrv_types::{FolderId, MessageFlags};

    use super::*;

    fn candidate(id: i64, size: u64) -> Candidate {
        Candidate {
            message: MessageId(id),
            folder: FolderId(1),
            uid: u32::try_from(id).unwrap(),
            date: 0,
            size,
            flags: MessageFlags::empty(),
        }
    }

    fn ids(group: &Group) -> Vec<i64> {
        group.messages.iter().map(|m| m.0).collect()
    }

    // GetNextGroupOfMessages: fill up to the limit, a big one alone, skip
    // what is done or gone, zero-size messages never block the queue.
    #[test]
    fn groups_fill_to_the_limit_and_big_messages_go_alone() {
        let mut queue = Queue::new(vec![
            candidate(1, 400),
            candidate(2, 500),
            candidate(3, 0),
            candidate(4, 300),
            candidate(5, 5_000),
            candidate(6, 100),
        ]);
        let none = |_: &Candidate| false;
        let first = next_group(&mut queue, 1_000, &none).unwrap();
        assert_eq!((ids(&first), first.bytes), (vec![1, 2], 900));
        let second = next_group(&mut queue, 1_000, &none).unwrap();
        assert_eq!(ids(&second), vec![4]);
        let third = next_group(&mut queue, 1_000, &none).unwrap();
        assert_eq!(ids(&third), vec![5], "at or above the limit, alone");
        let fourth = next_group(&mut queue, 1_000, &none).unwrap();
        assert_eq!(ids(&fourth), vec![6]);
        assert_eq!(next_group(&mut queue, 1_000, &none), None);
        assert_eq!(queue.pending(), 0);
    }

    #[test]
    fn downloaded_and_deleted_messages_are_skipped() {
        let mut queue = Queue::new(vec![candidate(1, 10), candidate(2, 10), candidate(3, 10)]);
        let skip = |c: &Candidate| c.message.0 == 2;
        let group = next_group(&mut queue, 100, &skip).unwrap();
        assert_eq!(ids(&group), vec![1, 3]);
    }

    // TryCurrentGroupAgain: three retries hand out the same group, the
    // fourth failure moves on.
    #[test]
    fn a_failed_group_is_retried_three_times_then_skipped() {
        let mut queue = Queue::new(vec![candidate(1, 10), candidate(2, 10)]);
        let none = |_: &Candidate| false;
        let first = next_group(&mut queue, 10, &none).unwrap();
        for _ in 0..GROUP_RETRY_COUNT {
            assert!(queue.retry_current());
            assert_eq!(next_group(&mut queue, 10, &none).unwrap(), first);
        }
        assert!(!queue.retry_current(), "the fourth failure gives up");
        let next = next_group(&mut queue, 10, &none).unwrap();
        assert_eq!(ids(&next), vec![2]);
    }
}
