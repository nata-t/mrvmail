//! How much to ask for at once, learned from how long the last request
//! took: `nsImapProtocol::AdjustChunkSize`, with Thunderbird's defaults
//! (`mail.imap.chunk_size` 65536, `chunk_add` 8192, `chunk_fast` 2 s,
//! `chunk_ideal` 4 s). Header batches count UIDs, body fetches count bytes.
use std::time::Duration;

// ANCHOR: adaptive_size
/// A request size that grows while requests come back fast and full,
/// holds while they take an acceptable time, and falls back when they
/// drag. Kept per account, in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdaptiveSize {
    pub current: u64,
    /// Where a slow request sends the size back to.
    pub start: u64,
    /// The step up, and the step down below `start`.
    pub add: u64,
    /// At most this long and the whole amount: grow.
    pub fast: Duration,
    /// At most this long: keep.
    pub ideal: Duration,
}

impl AdaptiveSize {
    /// Header batches: 500 UIDs to start, 250 more per fast batch.
    #[must_use]
    pub fn headers() -> Self {
        Self::new(500, 250)
    }

    /// Body chunks in bytes: Thunderbird's 64 KiB and 8 KiB.
    #[must_use]
    pub fn bytes() -> Self {
        Self::new(65_536, 8_192)
    }

    #[must_use]
    pub fn new(start: u64, add: u64) -> Self {
        Self {
            current: start,
            start,
            add,
            fast: Duration::from_secs(2),
            ideal: Duration::from_secs(4),
        }
    }

    /// Learns from one request that moved `amount` in `elapsed`, exactly as
    /// `AdjustChunkSize`: fast and full → `+add` (no ceiling); within
    /// `ideal` → unchanged; slow → back to `start`, or, already there or
    /// below, `-add` while that leaves more than `2 × add`.
    pub fn record(&mut self, elapsed: Duration, amount: u64) {
        if elapsed <= self.fast && amount >= self.current {
            self.current += self.add;
            return;
        }
        if elapsed <= self.ideal {
            return;
        }
        if self.current > self.start {
            self.current = self.start;
        } else if self.current > self.add * 2 {
            self.current -= self.add;
        }
    }

    /// Below this a body is fetched in one piece
    /// (`mail.imap.min_chunk_size_threshold`, 1.5 × the chunk).
    #[must_use]
    pub fn threshold(&self) -> u64 {
        self.current + self.current / 2
    }
}
// ANCHOR_END: adaptive_size

#[cfg(test)]
mod tests {
    use super::*;

    const S: fn(u64) -> Duration = Duration::from_secs;

    // AdjustChunkSize, line by line.
    #[test]
    fn grows_when_fast_and_full_holds_when_ideal_shrinks_when_slow() {
        let mut size = AdaptiveSize::bytes();
        size.record(S(1), 65_536);
        assert_eq!(size.current, 73_728, "fast and full: + add");
        size.record(S(2), 73_728);
        assert_eq!(size.current, 81_920, "2 s counts as fast");
        size.record(S(1), 100);
        assert_eq!(size.current, 81_920, "fast but short: a lying size, keep");
        size.record(S(4), 81_920);
        assert_eq!(size.current, 81_920, "within ideal: keep");
        size.record(S(5), 81_920);
        assert_eq!(size.current, 65_536, "slow: back to start");
        size.record(S(9), 65_536);
        assert_eq!(size.current, 57_344, "slow at start: - add");
        assert_eq!(size.threshold(), 86_016);
    }

    #[test]
    fn never_shrinks_to_two_adds_or_less() {
        let mut size = AdaptiveSize::new(1_000, 400);
        size.record(S(10), 1_000);
        assert_eq!(size.current, 600, "1000 > 800, so - 400");
        size.record(S(10), 600);
        assert_eq!(size.current, 600, "600 is not above 800: floor");
        let mut headers = AdaptiveSize::headers();
        headers.record(S(1), 500);
        assert_eq!(headers.current, 750);
        headers.record(S(30), 750);
        assert_eq!(headers.current, 500);
    }
}
