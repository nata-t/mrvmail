//! The per-account task: connect, refresh the folders, sync every folder,
//! then again on each `SyncNow`, on each `RefreshFolders` (folders only)
//! and every `server.check_every_minutes`; report the state throughout
//! (`nsImapIncomingServer`'s biff timer and `GetNewMessages`).
use std::sync::Arc;
use std::time::Duration;

use mrv_accounts::{TokenManager, spawn_refresher};
use mrv_store::{SettingScope, Store, get_setting};
use mrv_types::{AccountId, AccountStatus, AdaptiveSize, CancelToken};
use tokio::sync::{mpsc, watch};

use super::backoff::Backoff;
use super::cycle::{Work, answer};
use super::handle::{StatusReport, SupervisorHandle, SyncCommand};
use super::progress_throttle::ThrottledEvents;
use super::sync_loop::{AccountSyncReport, SyncPass, sync_account};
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
    /// The sync interval when `server.check_every_minutes` isn't set.
    pub default_interval: Duration,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            backoff: Backoff::default(),
            queue: 16,
            default_interval: Duration::from_mins(10),
        }
    }
}

/// The task behind a [`SupervisorHandle`].
pub struct AccountSupervisor {
    deps: SupervisorDeps,
    events: Arc<ThrottledEvents>,
    commands: mpsc::Receiver<SyncCommand>,
    status: watch::Sender<StatusReport>,
    cancel: CancelToken,
    backoff: Backoff,
    default_interval: Duration,
    sizes: AdaptiveSize,
}

impl AccountSupervisor {
    // ANCHOR: spawn
    /// Starts the account's task. It syncs at once, then on every command
    /// and every interval, and reports `Connecting`, `Online`, `Offline`
    /// or `NeedsAuth` through the events and the handle.
    #[must_use]
    pub fn spawn(deps: SupervisorDeps, config: SupervisorConfig) -> SupervisorHandle {
        let (commands, receiver) = mpsc::channel(config.queue);
        let (status, status_rx) = watch::channel(StatusReport::default());
        let cancel = CancelToken::new();
        let refresher = deps
            .token_manager
            .clone()
            .map(|manager| spawn_refresher(manager, cancel.clone()));
        let account = deps.account;
        let backend = Arc::clone(&deps.backend);
        let events = Arc::new(ThrottledEvents::new(Arc::clone(&deps.events)));
        let supervisor = Self {
            deps,
            events,
            commands: receiver,
            status,
            cancel: cancel.clone(),
            backoff: config.backoff,
            default_interval: config.default_interval,
            sizes: AdaptiveSize::headers(),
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
        self.report(AccountStatus::Connecting, None);
        let mut work = Work::Full(None);
        while !self.cancel.is_cancelled() {
            let outcome = self.cycle(work).await;
            let next = match outcome {
                Ok(()) => self.online().await,
                Err(error) => self.failed(&error).await,
            };
            let Some(next) = next else {
                return;
            };
            work = next;
        }
    }

    /// One cycle: the work asked for, its reply sent, and the real error
    /// kept for the state (a refused login must stay recognizable).
    async fn cycle(&mut self, work: Work) -> Result<(), SyncError> {
        match work {
            Work::FoldersOnly(reply) => answer(reply, self.refresh().await),
            Work::Full(reply) => {
                let result = self.full_pass().await;
                answer(reply, result)
            }
        }
    }

    async fn refresh(&self) -> Result<RefreshReport, SyncError> {
        let deps = &self.deps;
        refresh_folders(
            deps.backend.as_ref(),
            &deps.store,
            deps.account,
            self.events.as_ref(),
        )
        .await
    }

    // ANCHOR: full_pass
    /// Folders, then every folder's messages, with the current folder
    /// shown in the status while it runs.
    async fn full_pass(&mut self) -> Result<AccountSyncReport, SyncError> {
        let status = self.status.clone();
        let current = move |path: Option<&str>| {
            status.send_modify(|report| report.current = path.map(str::to_owned));
        };
        let events: Arc<dyn SyncEvents> = Arc::clone(&self.events) as Arc<dyn SyncEvents>;
        let mut pass = SyncPass {
            store: &self.deps.store,
            account: self.deps.account,
            events: events.as_ref(),
            sizes: &mut self.sizes,
            current: &current,
        };
        let report = sync_account(self.deps.backend.as_ref(), &mut pass).await?;
        self.status.send_modify(|status| {
            status.last_sync_at = Some(mrv_mailbox::unix_now());
            status.error = report.failed.first().map(|(_, text)| text.clone());
        });
        Ok(report)
    }
    // ANCHOR_END: full_pass

    /// Online until a command arrives or the interval passes; `None` when
    /// the handle is gone.
    async fn online(&mut self) -> Option<Work> {
        self.backoff.reset();
        let error = self.status.borrow().error.clone();
        self.report(AccountStatus::Online, error.as_deref());
        let interval = self.interval().await;
        tokio::select! {
            command = self.commands.recv() => command.map(Work::from),
            () = tokio::time::sleep(interval) => Some(Work::Full(None)),
        }
    }

    /// `server.check_every_minutes`, read each time so a change applies at
    /// the next wait.
    async fn interval(&self) -> Duration {
        let account = self.deps.account;
        let minutes = self
            .deps
            .store
            .readers()
            .read(move |conn| {
                get_setting(
                    conn,
                    &SettingScope::Account(account),
                    "server.check_every_minutes",
                )
            })
            .await
            .ok()
            .flatten()
            .and_then(|text| text.trim().parse::<u64>().ok());
        minutes.map_or(self.default_interval, |m| {
            Duration::from_secs(m.max(1) * 60)
        })
    }

    // ANCHOR: failed
    /// Offline with a growing wait before the next try; a refused login
    /// waits for a command instead, since retrying can't fix it. A command
    /// that arrives meanwhile cuts the wait short.
    async fn failed(&mut self, error: &SyncError) -> Option<Work> {
        let text = error.to_string();
        if matches!(error, SyncError::Backend(backend) if backend.is_auth()) {
            self.report(AccountStatus::NeedsAuth, Some(&text));
            return self.commands.recv().await.map(Work::from);
        }
        self.report(AccountStatus::Offline, Some(&text));
        let wait = self.backoff.next_wait();
        tracing::info!(account = self.deps.account.0, %text, ?wait, "sync failed; retrying");
        tokio::select! {
            command = self.commands.recv() => command.map(Work::from),
            () = tokio::time::sleep(wait) => Some(Work::Full(None)),
        }
    }
    // ANCHOR_END: failed

    fn report(&self, status: AccountStatus, error: Option<&str>) {
        self.status.send_modify(|report| {
            report.status = status;
            report.error = error.map(str::to_owned);
            report.current = None;
        });
        self.deps
            .events
            .account_status_changed(self.deps.account, status, error);
    }
}

/// A short wait for tests: 20 ms doubling to 100 ms.
#[cfg(test)]
pub(crate) fn fast_config() -> SupervisorConfig {
    SupervisorConfig {
        backoff: Backoff::new(Duration::from_millis(20), Duration::from_millis(100)),
        queue: 4,
        default_interval: Duration::from_secs(600),
    }
}
