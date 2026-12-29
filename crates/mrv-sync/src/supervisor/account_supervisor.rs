//! The supervisor loop: refresh folders on start and on request, report the
//! account's state, and come back with backoff after a failure.
use std::sync::Arc;

use mrv_accounts::{TokenManager, spawn_refresher};
use mrv_store::Store;
use mrv_types::{AccountId, AccountStatus, CancelToken};
use tokio::sync::{mpsc, watch};

use super::handle::{StatusReport, SupervisorHandle, SyncCommand};
use super::{Backoff, SupervisorState};
use crate::{MailBackend, RefreshReport, SyncError, SyncEvents, refresh_folders};

/// What one supervisor works with.
pub struct SupervisorDeps {
    pub account: AccountId,
    pub backend: Arc<dyn MailBackend>,
    pub store: Arc<Store>,
    pub events: Arc<dyn SyncEvents>,
    /// Set for an `OAuth2` account: the supervisor keeps its token fresh.
    pub token_manager: Option<Arc<TokenManager>>,
}

/// Timings, shorter in tests.
#[derive(Debug, Clone, Copy)]
pub struct SupervisorConfig {
    pub backoff: Backoff,
    /// How many commands may wait.
    pub queue: usize,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            backoff: Backoff::default(),
            queue: 16,
        }
    }
}

/// The task behind a [`SupervisorHandle`].
pub struct AccountSupervisor {
    deps: SupervisorDeps,
    commands: mpsc::Receiver<SyncCommand>,
    status: watch::Sender<StatusReport>,
    cancel: CancelToken,
    backoff: Backoff,
}

impl AccountSupervisor {
    // ANCHOR: spawn
    /// Starts the account's task. It refreshes folders at once, then on
    /// every `RefreshFolders`, and reports `Connecting`, `Online`,
    /// `Offline` or `NeedsAuth` through the events and the handle.
    #[must_use]
    pub fn spawn(deps: SupervisorDeps, config: SupervisorConfig) -> SupervisorHandle {
        let (commands, receiver) = mpsc::channel(config.queue);
        let (status, status_rx) = watch::channel(StatusReport {
            status: AccountStatus::Connecting,
            error: None,
        });
        let cancel = CancelToken::new();
        let refresher = deps
            .token_manager
            .clone()
            .map(|manager| spawn_refresher(manager, cancel.clone()));
        let account = deps.account;
        let backend = Arc::clone(&deps.backend);
        let supervisor = Self {
            deps,
            commands: receiver,
            status,
            cancel: cancel.clone(),
            backoff: config.backoff,
        };
        let task = tokio::spawn(supervisor.run());
        SupervisorHandle {
            account,
            backend,
            commands,
            status: status_rx,
            cancel,
            task,
            refresher,
        }
    }
    // ANCHOR_END: spawn

    async fn run(mut self) {
        self.report(SupervisorState::Connecting, None);
        let mut pending: Option<SyncCommand> = None;
        while !self.cancel.is_cancelled() {
            let result = self.refresh().await;
            if let Some(SyncCommand::RefreshFolders { reply: Some(reply) }) = pending.take() {
                let _ = reply.send(result.as_ref().map(Clone::clone).map_err(describe));
            }
            pending = match result {
                Ok(_) => self.online().await,
                Err(error) => self.failed(&error).await,
            };
            if pending.is_none() {
                return;
            }
        }
    }

    async fn refresh(&self) -> Result<RefreshReport, SyncError> {
        let deps = &self.deps;
        refresh_folders(
            deps.backend.as_ref(),
            &deps.store,
            deps.account,
            deps.events.as_ref(),
        )
        .await
    }

    /// Online until a command arrives; `None` when the handle is gone.
    async fn online(&mut self) -> Option<SyncCommand> {
        self.backoff.reset();
        self.report(SupervisorState::Online, None);
        self.commands.recv().await
    }

    // ANCHOR: failed
    /// Offline with a growing wait before the next try; a refused login
    /// waits for a command instead, since retrying can't fix it. A command
    /// that arrives meanwhile cuts the wait short.
    async fn failed(&mut self, error: &SyncError) -> Option<SyncCommand> {
        let text = error.to_string();
        if matches!(error, SyncError::Backend(backend) if backend.is_auth()) {
            self.report(SupervisorState::NeedsAuth, Some(&text));
            return self.commands.recv().await;
        }
        self.report(SupervisorState::Offline, Some(&text));
        let wait = self.backoff.next_wait();
        tracing::info!(account = self.deps.account.0, %text, ?wait, "folder refresh failed; retrying");
        tokio::select! {
            command = self.commands.recv() => command,
            () = tokio::time::sleep(wait) => Some(SyncCommand::RefreshFolders { reply: None }),
        }
    }
    // ANCHOR_END: failed

    fn report(&self, status: AccountStatus, error: Option<&str>) {
        let report = StatusReport {
            status,
            error: error.map(str::to_owned),
        };
        self.status.send_replace(report);
        self.deps
            .events
            .account_status_changed(self.deps.account, status, error);
    }
}

/// Errors aren't `Clone`; the waiting caller gets the same text in a new
/// `Protocol` error.
fn describe(error: &SyncError) -> SyncError {
    SyncError::Backend(crate::BackendError::Protocol(error.to_string()))
}

/// A short wait for tests: 20 ms doubling to 100 ms.
#[cfg(test)]
pub(crate) fn fast_config() -> SupervisorConfig {
    use std::time::Duration;
    SupervisorConfig {
        backoff: Backoff::new(Duration::from_millis(20), Duration::from_millis(100)),
        queue: 4,
    }
}
