//! New mail that arrives in a burst gets one notice (10.4.4): batches of
//! the same account within 2 s are joined, and the notice names the newest
//! message and the total count ("Work: 3 new messages").
use std::time::Duration;

use mrv_types::AccountId;
use tokio::time::Instant;

use super::NoticeSource;

/// How long a burst stays open after its first batch.
pub const BURST: Duration = Duration::from_secs(2);

/// Batches waiting to become notices, one per account.
#[derive(Debug, Default)]
pub struct NoticeBursts {
    open: Vec<(NoticeSource, Instant)>,
}

impl NoticeBursts {
    // ANCHOR: notice_bursts
    /// Adds `source`, joining an open burst of the same account: the
    /// counts add up and the later batch's newest message is named.
    pub fn add(&mut self, source: NoticeSource, now: Instant) {
        match self
            .open
            .iter_mut()
            .find(|(open, _)| open.account == source.account)
        {
            Some((open, _)) => {
                open.count += source.count;
                open.newest = source.newest;
            }
            None => self.open.push((source, now)),
        }
    }

    /// The bursts whose 2 s are over, in the order they opened.
    pub fn due(&mut self, now: Instant) -> Vec<NoticeSource> {
        let (due, open): (Vec<_>, Vec<_>) = self
            .open
            .drain(..)
            .partition(|(_, opened)| now >= *opened + BURST);
        self.open = open;
        due.into_iter().map(|(source, _)| source).collect()
    }
    // ANCHOR_END: notice_bursts

    /// When the next burst closes.
    #[must_use]
    pub fn next_due(&self) -> Option<Instant> {
        self.open.iter().map(|(_, opened)| *opened + BURST).min()
    }

    #[must_use]
    pub fn is_open(&self, account: AccountId) -> bool {
        self.open
            .iter()
            .any(|(source, _)| source.account == account)
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::MessageId;

    use super::*;
    use crate::notify::NoticeMessage;

    fn batch(account: i64, count: usize, newest: i64) -> NoticeSource {
        NoticeSource {
            account: AccountId(account),
            account_name: format!("Account {account}"),
            count,
            newest: NoticeMessage {
                id: MessageId(newest),
                sender: "a".into(),
                subject: "s".into(),
                preview: String::new(),
            },
        }
    }

    #[test]
    fn batches_within_two_seconds_join_per_account() {
        let start = Instant::now();
        let mut bursts = NoticeBursts::default();
        bursts.add(batch(1, 1, 10), start);
        bursts.add(batch(2, 1, 20), start + Duration::from_millis(500));
        bursts.add(batch(1, 2, 12), start + Duration::from_millis(1500));
        assert_eq!(bursts.due(start + Duration::from_millis(1999)), vec![]);
        assert_eq!(bursts.next_due(), Some(start + BURST));
        let due = bursts.due(start + BURST);
        assert_eq!(due.len(), 1);
        assert_eq!((due[0].count, due[0].newest.id), (3, MessageId(12)));
        assert!(bursts.is_open(AccountId(2)));
        let rest = bursts.due(start + Duration::from_millis(2500));
        assert_eq!(rest.len(), 1);
        assert_eq!(bursts.next_due(), None);
    }
}
