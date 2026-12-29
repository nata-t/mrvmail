//! Which bodies to fetch first (`nsDefaultAutoSyncMsgStrategy::Sort`), which
//! to skip (`IsExcluded`), and which folders come first
//! (`nsDefaultAutoSyncFolderStrategy::Sort`).
use std::cmp::Ordering;

use mrv_types::{FolderFlags, FolderId, MessageFlags, MessageId};

/// Messages up to this size go before larger ones (`kFirstPassMessageSize`).
pub const FIRST_PASS_SIZE: u64 = 60 * 1024;

/// One message the prefetch may download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub message: MessageId,
    pub folder: FolderId,
    pub uid: u32,
    /// Unix seconds.
    pub date: i64,
    /// `RFC822.SIZE` in bytes.
    pub size: u64,
    pub flags: MessageFlags,
}

/// The account's limits: `sync.prefetch_max_age_days` and
/// `sync.prefetch_max_message_kb`, 0 meaning no limit (decision 0028).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PrefetchSettings {
    pub max_age_days: u32,
    pub max_message_kb: u32,
    /// Unix seconds; the age limit is measured from here.
    pub now: i64,
}

// ANCHOR: sort_candidates
/// Thunderbird's order: messages of 60 KB or less before larger ones; the
/// small ones newest first, then smaller first; the large ones smaller
/// first.
pub fn sort_candidates(candidates: &mut [Candidate]) {
    candidates.sort_by(|a, b| {
        let (small_a, small_b) = (a.size <= FIRST_PASS_SIZE, b.size <= FIRST_PASS_SIZE);
        match (small_a, small_b) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => b.date.cmp(&a.date).then(a.size.cmp(&b.size)),
            (false, false) => a.size.cmp(&b.size),
        }
    });
}
// ANCHOR_END: sort_candidates

// ANCHOR: is_excluded
/// `IsExcluded` (older than the age limit, when there is one), plus the
/// size limit and `DoesMsgFitDownloadCriteria`'s rule that a message marked
/// deleted on the server isn't worth downloading.
#[must_use]
pub fn is_excluded(candidate: &Candidate, settings: &PrefetchSettings) -> bool {
    if candidate.flags.contains(MessageFlags::IMAP_DELETED) {
        return true;
    }
    if settings.max_age_days > 0 {
        let cutoff = settings.now - i64::from(settings.max_age_days) * 86_400;
        if candidate.date < cutoff {
            return true;
        }
    }
    settings.max_message_kb > 0 && candidate.size > u64::from(settings.max_message_kb) * 1_024
}
// ANCHOR_END: is_excluded

/// Folder order: Inbox, Drafts, Sent, everything else, then Junk and Trash
/// (`nsDefaultAutoSyncFolderStrategy::Sort`, with Junk and Trash last as
/// the plan asks). Lower comes first.
#[must_use]
pub fn folder_rank(flags: FolderFlags) -> u8 {
    if flags.contains(FolderFlags::INBOX) {
        0
    } else if flags.contains(FolderFlags::DRAFTS) {
        1
    } else if flags.contains(FolderFlags::SENT_MAIL) {
        2
    } else if flags.contains(FolderFlags::JUNK) {
        4
    } else if flags.contains(FolderFlags::TRASH) {
        5
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: i64, date: i64, size: u64) -> Candidate {
        Candidate {
            message: MessageId(id),
            folder: FolderId(1),
            uid: u32::try_from(id).unwrap(),
            date,
            size,
            flags: MessageFlags::empty(),
        }
    }

    // nsDefaultAutoSyncMsgStrategy::Sort.
    #[test]
    fn small_newest_first_then_large_smallest_first() {
        let mut list = vec![
            candidate(1, 100, 200_000),
            candidate(2, 300, 1_000),
            candidate(3, 500, 2_000),
            candidate(4, 500, 1_500),
            candidate(5, 50, 90_000),
        ];
        sort_candidates(&mut list);
        let order: Vec<i64> = list.iter().map(|c| c.message.0).collect();
        assert_eq!(order, vec![4, 3, 2, 5, 1]);
    }

    // test_autosync_date_constraints.js: with autosync_max_age_days 4,
    // messages 2 days old stay, 8 and 10 days old are excluded.
    #[test]
    fn the_age_limit_excludes_older_messages_only_when_set() {
        let day = 86_400;
        let now = 1_000 * day;
        let settings = PrefetchSettings {
            max_age_days: 4,
            max_message_kb: 0,
            now,
        };
        assert!(!is_excluded(
            &candidate(1, now - 2 * day - 3_600, 10),
            &settings
        ));
        assert!(is_excluded(
            &candidate(2, now - 8 * day - 3_600, 10),
            &settings
        ));
        assert!(is_excluded(
            &candidate(3, now - 10 * day - 3_600, 10),
            &settings
        ));
        let unlimited = PrefetchSettings {
            max_age_days: 0,
            ..settings
        };
        assert!(!is_excluded(&candidate(3, now - 10 * day, 10), &unlimited));
    }

    #[test]
    fn the_size_limit_and_server_deleted_messages() {
        let settings = PrefetchSettings {
            max_age_days: 0,
            max_message_kb: 100,
            now: 0,
        };
        assert!(!is_excluded(&candidate(1, 0, 100 * 1_024), &settings));
        assert!(is_excluded(&candidate(2, 0, 100 * 1_024 + 1), &settings));
        let mut deleted = candidate(3, 0, 10);
        deleted.flags = MessageFlags::IMAP_DELETED;
        assert!(is_excluded(&deleted, &PrefetchSettings::default()));
    }

    #[test]
    fn folders_go_inbox_drafts_sent_others_junk_trash() {
        let ranks = [
            folder_rank(FolderFlags::INBOX),
            folder_rank(FolderFlags::DRAFTS),
            folder_rank(FolderFlags::SENT_MAIL),
            folder_rank(FolderFlags::MAIL),
            folder_rank(FolderFlags::JUNK),
            folder_rank(FolderFlags::TRASH),
        ];
        assert_eq!(ranks, [0, 1, 2, 3, 4, 5]);
    }
}
