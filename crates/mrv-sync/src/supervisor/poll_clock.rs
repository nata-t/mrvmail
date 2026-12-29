//! When the supervisor polls next (10.2.4): every folder on the account's
//! interval, with Thunderbird's jitter so many accounts don't check at the
//! same moment, and the folder open in the UI on its shorter interval.
use std::time::Duration;

use mrv_types::FolderId;
use rand::RngExt;
use tokio::time::Instant;

use crate::{PollSettings, PollTick};

// ANCHOR: jittered
/// `interval` moved by up to 5% either way, at least 1 s and at most 30 s
/// (`nsMsgBiffManager::SetNextBiffTime`, `mail.biff.add_interval_jitter`).
pub(super) fn jittered(interval: Duration, rng: &mut impl RngExt) -> Duration {
    let reach = (interval / 20).clamp(Duration::from_secs(1), Duration::from_secs(30));
    let offset = rng.random_range(Duration::ZERO..reach);
    if rng.random_bool(0.5) {
        interval + offset
    } else {
        interval.saturating_sub(offset)
    }
}
// ANCHOR_END: jittered

/// The next poll times of one account.
pub(super) struct PollClock {
    next_all: Instant,
    next_visible: Option<Instant>,
    visible: Option<FolderId>,
}

impl PollClock {
    /// The first poll is due now.
    pub(super) fn new() -> Self {
        Self {
            next_all: Instant::now(),
            next_visible: None,
            visible: None,
        }
    }

    /// An `All` poll just ran: the next is one (jittered) interval away,
    /// and so is the open folder's, since it was just probed too.
    pub(super) fn after_all(&mut self, settings: &PollSettings) {
        let interval = settings.check_interval;
        let wait = if settings.add_jitter {
            jittered(interval, &mut rand::rng())
        } else {
            interval
        };
        self.next_all = Instant::now() + wait;
        self.after_visible(settings);
    }

    /// The open folder was probed.
    pub(super) fn after_visible(&mut self, settings: &PollSettings) {
        self.next_visible = self
            .visible
            .map(|_| Instant::now() + settings.visible_folder_interval);
    }

    /// The UI opened `folder` (or none); it is probed at once.
    pub(super) fn set_visible(&mut self, folder: Option<FolderId>) {
        self.visible = folder;
        self.next_visible = folder.map(|_| Instant::now());
    }

    pub(super) fn visible(&self) -> Option<FolderId> {
        self.visible
    }

    /// The next poll due, and which kind.
    pub(super) fn next(&self) -> (Instant, PollTick) {
        match self.next_visible {
            Some(at) if at < self.next_all => (at, PollTick::Visible),
            _ => (self.next_all, PollTick::All),
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn polls_come_every_10_min_with_jitter_and_the_open_folder_every_2() {
        let settings = PollSettings::default();
        let mut clock = PollClock::new();
        let start = Instant::now();
        assert_eq!(
            clock.next(),
            (start, PollTick::All),
            "the first poll is now"
        );
        clock.after_all(&settings);
        let (at, tick) = clock.next();
        assert_eq!(tick, PollTick::All);
        assert!((at - start).abs_diff(Duration::from_mins(10)) < Duration::from_secs(30));

        let work = FolderId(4);
        clock.set_visible(Some(work));
        assert_eq!(
            clock.next(),
            (start, PollTick::Visible),
            "opened: probed now"
        );
        clock.after_visible(&settings);
        let two = start + Duration::from_mins(2);
        assert_eq!(clock.next(), (two, PollTick::Visible));
        tokio::time::advance(Duration::from_mins(2)).await;
        clock.after_visible(&settings);
        assert_eq!(
            clock.next(),
            (two + Duration::from_mins(2), PollTick::Visible)
        );
        clock.set_visible(None);
        assert_eq!(
            clock.next(),
            (at, PollTick::All),
            "closed: back to the account's"
        );
    }

    #[test]
    fn jitter_off_keeps_the_interval() {
        let settings = PollSettings {
            add_jitter: false,
            ..PollSettings::default()
        };
        let mut clock = PollClock::new();
        let before = Instant::now();
        clock.after_all(&settings);
        let wait = clock.next().0 - before;
        assert!(
            wait >= Duration::from_mins(10)
                && wait < Duration::from_mins(10) + Duration::from_secs(1)
        );
    }

    #[test]
    fn jitter_stays_within_thunderbirds_bounds() {
        let mut rng = StdRng::seed_from_u64(7);
        let ten = Duration::from_mins(10);
        let waits: Vec<Duration> = (0..500).map(|_| jittered(ten, &mut rng)).collect();
        let window = Duration::from_secs(30);
        assert!(waits.iter().all(|w| w.abs_diff(ten) < window));
        assert!(waits.iter().any(|w| *w < ten) && waits.iter().any(|w| *w > ten));
        let minute = Duration::from_mins(1);
        let short = jittered(minute, &mut rng);
        assert!(
            short.abs_diff(minute) < Duration::from_secs(3),
            "5% of 1 min"
        );
    }
}
