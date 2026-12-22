use std::sync::Arc;

use mrv_net::{Dialer, MxResolver};
use mrv_types::{CancelToken, SetupId, SetupStage};
use tokio::sync::watch;

use super::AccountSetup;
use crate::{
    AccountConfig, Guesser, HostTry, PlaceholderValues, TryProgress, Which, discover, guess_config,
    replace_placeholders,
};

/// What one lookup task needs.
pub(super) struct LookupJob {
    pub id: SetupId,
    pub values: PlaceholderValues,
    pub cancel: CancelToken,
    /// Set to `true` when the lookup ends, found or not.
    pub done: watch::Sender<bool>,
}

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    // ANCHOR: run_lookup
    /// The background half of `start_setup`. The config is stored before
    /// `Found` goes out, so a listener can fetch it right away.
    pub(super) async fn run_lookup(self: Arc<Self>, job: LookupJob) {
        let LookupJob {
            id,
            values,
            cancel,
            done,
        } = job;
        self.emit(id, SetupStage::LookingUp);
        let mut config = self.find_config(id, &values.email, &cancel).await;
        if !cancel.is_cancelled() {
            if let Some(found) = &mut config
                && replace_placeholders(found, &values).is_err()
            {
                config = None;
            }
            let stage = match config {
                Some(_) => SetupStage::Found,
                None => SetupStage::NotFound,
            };
            if self.with_session(id, |s| s.config = config).is_ok() {
                self.emit(id, stage);
            }
        }
        let _ = done.send(true);
    }
    // ANCHOR_END: run_lookup

    /// Published settings, else guessed ones; `None` when neither works.
    async fn find_config(
        &self,
        id: SetupId,
        email: &str,
        cancel: &CancelToken,
    ) -> Option<AccountConfig> {
        match discover(&self.env.autoconfig, email, cancel).await {
            Ok(Some(config)) => return Some(config),
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(%error, "autoconfig lookup failed");
                return None;
            }
        }
        if cancel.is_cancelled() {
            return None;
        }
        let domain = email.rsplit('@').next().unwrap_or_default();
        let events = Arc::clone(&self.accounts.events);
        let progress: TryProgress = Arc::new(move |try_: &HostTry| {
            let stage = SetupStage::Guessing {
                host: try_.host.clone(),
                port: try_.port,
            };
            events.setup_progress(id, stage);
        });
        let cx =
            Guesser::new(&self.env.dialer, self.env.guess, cancel.clone()).with_progress(progress);
        guess_config(&cx, domain, None, Which::Both).await.ok()
    }
}
