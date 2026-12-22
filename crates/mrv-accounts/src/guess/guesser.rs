use std::sync::Arc;

use mrv_net::Dialer;
use mrv_types::{CancelToken, ServerRole};

use super::{GuessOptions, HostTry};

/// Which servers to guess (`which` in `guessConfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Incoming,
    Outgoing,
    Both,
}

impl Which {
    pub(super) fn includes(self, role: ServerRole) -> bool {
        match (self, role) {
            (Self::Both, _) => true,
            (Self::Incoming, role) => role == ServerRole::Incoming,
            (Self::Outgoing, role) => role == ServerRole::Outgoing,
        }
    }
}

/// Called as each try starts, so the setup can show "Trying host:port"
/// (`HostDetector` `_progressCallback`).
pub type TryProgress = Arc<dyn Fn(&HostTry) + Send + Sync>;

/// What guessing needs: a dialer (tests map host names to fakes), the
/// `autoconfig.guess_*` options, the setup's cancel token and, optionally,
/// who to tell about each try.
pub struct Guesser<D> {
    pub dialer: D,
    pub options: GuessOptions,
    pub cancel: CancelToken,
    pub progress: Option<TryProgress>,
}

impl<D: Dialer> Guesser<D> {
    #[must_use]
    pub fn new(dialer: D, options: GuessOptions, cancel: CancelToken) -> Self {
        Self {
            dialer,
            options,
            cancel,
            progress: None,
        }
    }

    /// Reports each try to `progress` as it starts.
    #[must_use]
    pub fn with_progress(mut self, progress: TryProgress) -> Self {
        self.progress = Some(progress);
        self
    }
}
