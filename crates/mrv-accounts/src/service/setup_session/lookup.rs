use std::sync::Arc;

use mrv_net::{Dialer, MxResolver};
use mrv_types::{CancelToken, SetupId, SetupStage};
use tokio::sync::watch;

use super::{AccountSetup, check_values};
use crate::{
    AccountConfig, AccountsError, Guesser, HostTry, PlaceholderValues, TryProgress, Which,
    discover, guess_config, replace_placeholders,
};

/// What one lookup task needs.
pub(super) struct LookupJob {
    pub id: SetupId,
    pub values: PlaceholderValues,
    /// What the manual form holds, for a re-test: only guessing runs, from it.
    pub partial: Option<AccountConfig>,
    pub cancel: CancelToken,
    /// Set to `true` when the lookup ends, found or not.
    pub done: watch::Sender<bool>,
}

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    // ANCHOR: retest_setup
    /// "Re-test" on the manual form (`email-manual-incoming-form.mjs`):
    /// guesses again from what the user typed, where a set host is the only
    /// host tried and a port of 0 means "detect" (`guessConfig` with a
    /// partial config). Returns at once and reports stages as
    /// `start_setup` does, ending in `Found` or `NotFound`; a lookup still
    /// running is cancelled.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownSetup`], or [`AccountsError::InvalidAddress`]
    /// and [`AccountsError::EmptyName`] for the partial config's identity.
    pub fn retest_setup(
        self: &Arc<Self>,
        id: SetupId,
        partial: AccountConfig,
    ) -> Result<(), AccountsError> {
        let values = PlaceholderValues {
            real_name: partial.identity.real_name.trim().to_owned(),
            email: partial.identity.email.trim().to_owned(),
        };
        check_values(&values)?;
        let (done, lookup_done) = watch::channel(false);
        let cancel = CancelToken::new();
        let previous = self.with_session(id, |session| {
            session.lookup_done = lookup_done;
            session.verified = None;
            std::mem::replace(&mut session.cancel, cancel.clone())
        })?;
        previous.cancel();
        let job = LookupJob {
            id,
            values,
            partial: Some(partial),
            cancel,
            done,
        };
        tokio::spawn(Arc::clone(self).run_lookup(job));
        Ok(())
    }
    // ANCHOR_END: retest_setup

    // ANCHOR: run_lookup
    /// The background half of `start_setup` and `retest_setup`. The config
    /// is stored before `Found` goes out, so a listener can fetch it right
    /// away; after a re-test that found nothing, the typed config stays.
    pub(super) async fn run_lookup(self: Arc<Self>, job: LookupJob) {
        let id = job.id;
        self.emit(id, SetupStage::LookingUp);
        let mut config = self.find_config(&job).await;
        if !job.cancel.is_cancelled() {
            if let Some(found) = &mut config
                && replace_placeholders(found, &job.values).is_err()
            {
                config = None;
            }
            let stage = match config {
                Some(_) => SetupStage::Found,
                None => SetupStage::NotFound,
            };
            let kept = config.or(job.partial);
            if self.with_session(id, |s| s.config = kept).is_ok() {
                self.emit(id, stage);
            }
        }
        let _ = job.done.send(true);
    }
    // ANCHOR_END: run_lookup

    /// Published settings, else guessed ones; `None` when neither works.
    /// A re-test (`partial`) only guesses.
    async fn find_config(&self, job: &LookupJob) -> Option<AccountConfig> {
        if job.partial.is_some() {
            return self.guess(job).await;
        }
        match discover(&self.env.autoconfig, &job.values.email, &job.cancel).await {
            Ok(Some(config)) => return Some(config),
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(%error, "autoconfig lookup failed");
                return None;
            }
        }
        if job.cancel.is_cancelled() {
            return None;
        }
        self.guess(job).await
    }

    /// Probes for servers, from the job's partial config if any, reporting
    /// each try as a `Guessing` stage.
    async fn guess(&self, job: &LookupJob) -> Option<AccountConfig> {
        let id = job.id;
        let domain = job.values.email.rsplit('@').next().unwrap_or_default();
        let events = Arc::clone(&self.accounts.events);
        let progress: TryProgress = Arc::new(move |try_: &HostTry| {
            let stage = SetupStage::Guessing {
                host: try_.host.clone(),
                port: try_.port,
            };
            events.setup_progress(id, stage);
        });
        let cx = Guesser::new(&self.env.dialer, self.env.guess, job.cancel.clone())
            .with_progress(progress);
        guess_config(&cx, domain, job.partial.clone(), Which::Both)
            .await
            .ok()
    }
}
