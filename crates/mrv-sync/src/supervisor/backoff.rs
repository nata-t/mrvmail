//! Waiting longer after each failure (10.3.1): exponential backoff with
//! full jitter, a random wait between zero and `min(cap, base × 2^attempt)`,
//! so many accounts that lost the same network don't reconnect in step.
//! A success starts it over.
use std::time::Duration;

use rand::RngExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    base: Duration,
    cap: Duration,
    /// Failures since the last success.
    attempt: u32,
}

impl Backoff {
    /// Doubles from `base` up to `cap`.
    #[must_use]
    pub fn new(base: Duration, cap: Duration) -> Self {
        Self {
            base,
            cap,
            attempt: 0,
        }
    }

    // ANCHOR: next_delay
    /// The longest the next wait can be: `min(cap, base × 2^attempt)`.
    #[must_use]
    pub fn ceiling(&self) -> Duration {
        let factor = 2u32.saturating_pow(self.attempt.min(31));
        self.base.saturating_mul(factor).min(self.cap)
    }

    /// How long to wait now: uniform between zero and the ceiling. The next
    /// ceiling is twice as high, up to the cap.
    pub fn next_delay(&mut self, rng: &mut impl RngExt) -> Duration {
        let ceiling = self.ceiling();
        self.attempt = self.attempt.saturating_add(1);
        rng.random_range(Duration::ZERO..=ceiling)
    }
    // ANCHOR_END: next_delay

    /// Back to the shortest wait, after a success.
    pub fn reset(&mut self) {
        self.attempt = 0;
    }
}

impl Default for Backoff {
    /// 1 s doubling to 5 minutes.
    fn default() -> Self {
        Self::new(Duration::from_secs(1), Duration::from_mins(5))
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;

    #[test]
    fn ceilings_double_from_one_second_to_five_minutes() {
        let mut backoff = Backoff::default();
        let mut rng = StdRng::seed_from_u64(1);
        let mut ceilings = Vec::new();
        for _ in 0..11 {
            ceilings.push(backoff.ceiling().as_secs());
            backoff.next_delay(&mut rng);
        }
        assert_eq!(ceilings, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]);
        backoff.reset();
        assert_eq!(backoff.ceiling(), Duration::from_secs(1));
    }

    #[test]
    fn delays_stay_within_their_ceiling_and_grow_until_the_cap() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut means = Vec::new();
        for attempts in [0, 3, 6, 9, 20] {
            let total: Duration = (0..200)
                .map(|_| {
                    let mut backoff = Backoff::default();
                    for _ in 0..attempts {
                        let _ = backoff.next_delay(&mut rng);
                    }
                    let ceiling = backoff.ceiling();
                    let delay = backoff.next_delay(&mut rng);
                    assert!(delay <= ceiling);
                    delay
                })
                .sum();
            means.push(total / 200);
        }
        // Attempts 9 and 20 are both capped at 300 s; only the uncapped grow.
        assert!(means[..4].windows(2).all(|w| w[0] < w[1]), "{means:?}");
        let capped = means[4].as_secs_f64();
        assert!(
            (120.0..180.0).contains(&capped),
            "about half of 300 s: {capped}"
        );
    }

    #[test]
    fn huge_attempt_counts_never_overflow() {
        let mut backoff = Backoff {
            attempt: u32::MAX,
            ..Backoff::default()
        };
        assert_eq!(backoff.ceiling(), Duration::from_mins(5));
        let mut rng = StdRng::seed_from_u64(3);
        assert!(backoff.next_delay(&mut rng) <= Duration::from_mins(5));
    }
}
