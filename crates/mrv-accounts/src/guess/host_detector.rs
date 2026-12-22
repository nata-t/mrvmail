use std::time::Duration;

use futures_util::StreamExt;
use futures_util::stream::FuturesUnordered;
use mrv_net::{CertProblem, Dialer, TlsPolicy};
use mrv_types::{AuthMethod, CancelToken};

use super::check_finished::{Outcome, check_finished};
use super::{GuessError, HostTry, ProbeError, TryProgress, advertised_auth_methods, probe};
use crate::autoconfig::cancelled;

/// How long try *n* waits before it starts: *n* × 100 ms (`_tryAll`).
pub const STAGGER: Duration = Duration::from_millis(100);

/// A try that answered like a mail server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub try_: HostTry,
    /// What it advertised, best first (`HostTry.authMethods`).
    pub auth_methods: Vec<AuthMethod>,
    /// Set when it only answered with its own untrusted or expired
    /// certificate pinned (`selfSignedCert`); the UI asks the user.
    pub cert_problem: Option<CertProblem>,
}

/// The detector's answer: the best try and, for incoming, a success of
/// another protocol (POP3 from Phase 20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub best: Found,
    pub alternatives: Vec<Found>,
}

impl Detected {
    /// The best try's certificate problem, kept for the UI.
    #[must_use]
    pub fn cert_problem(&self) -> Option<CertProblem> {
        self.best.cert_problem
    }
}

/// Probes tries in parallel and picks the best that works (`HostDetector`).
pub struct HostDetector<'a, D> {
    dialer: &'a D,
    timeout: Duration,
    progress: Option<TryProgress>,
}

impl<'a, D: Dialer> HostDetector<'a, D> {
    /// A detector that gives each probe `timeout`.
    #[must_use]
    pub fn new(dialer: &'a D, timeout: Duration) -> Self {
        Self {
            dialer,
            timeout,
            progress: None,
        }
    }

    /// Tells `progress` about each try as it starts.
    #[must_use]
    pub fn with_progress(mut self, progress: Option<TryProgress>) -> Self {
        self.progress = progress;
        self
    }

    // ANCHOR: run
    /// Starts every try, try *n* after *n* × [`STAGGER`], and returns as soon
    /// as [`check_finished`] is sure; the tries still running are dropped.
    /// `tries` must be in preference order (`sort_tries_by_preference`).
    ///
    /// # Errors
    ///
    /// [`GuessError::NotFound`] when every try failed,
    /// [`GuessError::Cancelled`] when `cancel` was set.
    pub async fn run(
        &self,
        tries: &[HostTry],
        cancel: &CancelToken,
    ) -> Result<Detected, GuessError> {
        let mut outcomes: Vec<Outcome<Found>> = tries.iter().map(|_| Outcome::Pending).collect();
        let mut running: FuturesUnordered<_> = tries
            .iter()
            .enumerate()
            .zip(0_u32..)
            .map(|((index, try_), n)| async move {
                tokio::time::sleep(STAGGER * n).await;
                if let Some(progress) = &self.progress {
                    progress(try_);
                }
                (index, self.try_one(try_).await)
            })
            .collect();
        loop {
            let (index, result) = tokio::select! {
                biased;
                () = cancelled(cancel) => return Err(GuessError::Cancelled),
                next = running.next() => match next {
                    Some(done) => done,
                    None => return Err(GuessError::NotFound),
                },
            };
            outcomes[index] = outcome(&tries[index], result);
            if let Some((best, alternative)) = check_finished(tries, &outcomes) {
                return detected(&mut outcomes, best, alternative).ok_or(GuessError::NotFound);
            }
        }
    }
    // ANCHOR_END: run

    // ANCHOR: try_one
    /// One try; an untrusted or expired certificate is tried again with
    /// its fingerprint pinned, and kept as the result's problem
    /// (`_processResult` with `ERROR_UNTRUSTED` / `ERROR_TIME`). A host
    /// mismatch fails the try.
    async fn try_one(&self, try_: &HostTry) -> Result<Found, ProbeError> {
        let (lines, cert_problem) =
            match probe(self.dialer, try_, TlsPolicy::Verify, self.timeout).await {
                Err(ProbeError::Cert(problem)) if problem.is_overridable() => {
                    let pinned = TlsPolicy::Pinned {
                        sha256: problem.sha256,
                    };
                    (
                        probe(self.dialer, try_, pinned, self.timeout).await?,
                        Some(problem),
                    )
                }
                other => (other?, None),
            };
        Ok(Found {
            try_: try_.clone(),
            auth_methods: advertised_auth_methods(try_.protocol, &lines),
            cert_problem,
        })
    }
    // ANCHOR_END: try_one
}

fn outcome(try_: &HostTry, result: Result<Found, ProbeError>) -> Outcome<Found> {
    match result {
        Ok(found) => Outcome::Found(found),
        Err(error) => {
            tracing::debug!(host = %try_.host, port = try_.port, %error, "guess try failed");
            Outcome::Failed
        }
    }
}

/// Takes the winners out of `outcomes`; `None` only if `best` wasn't found,
/// which [`check_finished`] never returns.
fn detected(
    outcomes: &mut [Outcome<Found>],
    best: usize,
    alternative: Option<usize>,
) -> Option<Detected> {
    let mut take = |index: usize| match std::mem::replace(&mut outcomes[index], Outcome::Failed) {
        Outcome::Found(found) => Some(found),
        _ => None,
    };
    let alternatives = alternative.and_then(&mut take).into_iter().collect();
    let best = take(best)?;
    Some(Detected { best, alternatives })
}

#[cfg(test)]
#[path = "host_detector_tests.rs"]
mod tests;
