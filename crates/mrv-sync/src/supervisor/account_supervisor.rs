//! The per-account task: connect, refresh the folders, sync every folder,
//! then again on each `SyncNow`, on each `RefreshFolders` (folders only)
//! and every `server.check_every_minutes`; one folder on each `SyncFolder`
//! from the IDLE loop it keeps running beside it (10.1.6); report the
//! state throughout (`nsImapIncomingServer`'s biff timer and
//! `GetNewMessages`).
use std::sync::Arc;
use std::time::Duration;

use mrv_accounts::{TokenManager, spawn_refresher};
use mrv_store::Store;
use mrv_types::{AccountId, AccountStatus, AdaptiveSize, CancelToken, ConnectionState};
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use super::backoff::Backoff;
use super::cycle::{Work, answer};
use super::handle::{StatusReport, SupervisorHandle, SyncCommand};
use super::progress_throttle::ThrottledEvents;
use super::push_task::PushSlot;
use crate::{IdleTiming, MailBackend, SyncError, SyncEvents};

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
    /// The IDLE loop's waits (10.1.5).
    pub idle: IdleTiming,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            backoff: Backoff::default(),
            queue: 16,
            default_interval: Duration::from_mins(10),
            idle: IdleTiming::default(),
        }
    }
}

/// The task behind a [`SupervisorHandle`].
pub struct AccountSupervisor {
    pub(super) deps: SupervisorDeps,
    pub(super) events: Arc<ThrottledEvents>,
    commands: mpsc::Receiver<SyncCommand>,
    /// For the IDLE loop's requests; weak, so it never keeps the queue open.
    own_commands: mpsc::WeakSender<SyncCommand>,
    pub(super) status: watch::Sender<StatusReport>,
    cancel: CancelToken,
    backoff: Backoff,
    pub(super) default_interval: Duration,
    pub(super) sizes: AdaptiveSize,
    push: PushSlot,
    /// When the last full pass ran; the next is due an interval later.
    last_full: Instant,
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
            own_commands: commands.downgrade(),
            status,
            cancel: cancel.clone(),
            backoff: config.backoff,
            default_interval: config.default_interval,
            sizes: AdaptiveSize::headers(),
            push: PushSlot::new(config.backoff, config.idle),
            last_full: Instant::now(),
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
        self.connection(ConnectionState::Connecting);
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
                self.last_full = Instant::now();
                let result = self.full_pass().await;
                answer(reply, result)
            }
            Work::Folder(folder, reply) => answer(reply, self.folder_pass(&folder).await),
            Work::Wake => Ok(()),
        }
    }

    // ANCHOR: online
    /// Online until a command arrives, the interval since the last full
    /// pass is over, or the IDLE loop stops or is due to start again;
    /// `None` when the handle is gone.
    async fn online(&mut self) -> Option<Work> {
        self.backoff.reset();
        let error = self.status.borrow().error.clone();
        self.report(AccountStatus::Online, error.as_deref());
        let state = self.push.ensure(&self.deps, &self.own_commands).await;
        self.connection(state);
        let due = self.last_full + self.interval().await;
        let wake = self.push.wake_at().map_or(due, |at| at.min(due));
        tokio::select! {
            command = self.commands.recv() => command.map(Work::from),
            () = tokio::time::sleep_until(wake), if wake < due => Some(Work::Wake),
            () = tokio::time::sleep_until(due) => Some(Work::Full(None)),
            // A lost IDLE connection: a full pass finds out whether the
            // server is still there.
            () = self.push.ended() => Some(Work::Full(None)),
        }
    }
    // ANCHOR_END: online

    // ANCHOR: failed
    /// Offline with a growing wait before the next try; a refused login
    /// waits for a command instead, since retrying can't fix it. A command
    /// that arrives meanwhile cuts the wait short.
    async fn failed(&mut self, error: &SyncError) -> Option<Work> {
        let text = error.to_string();
        if matches!(error, SyncError::Backend(backend) if backend.is_auth()) {
            self.report(AccountStatus::NeedsAuth, Some(&text));
            self.connection(ConnectionState::NeedsAuth);
            return self.commands.recv().await.map(Work::from);
        }
        self.report(AccountStatus::Offline, Some(&text));
        let wait = self.backoff.next_wait();
        let retry_at = mrv_mailbox::unix_now() + i64::try_from(wait.as_secs()).unwrap_or(i64::MAX);
        self.connection(ConnectionState::Reconnecting { retry_at });
        tracing::info!(account = self.deps.account.0, %text, ?wait, "sync failed; retrying");
        tokio::select! {
            command = self.commands.recv() => command.map(Work::from),
            () = tokio::time::sleep(wait) => Some(Work::Full(None)),
        }
    }
    // ANCHOR_END: failed

    fn connection(&self, state: ConnectionState) {
        self.deps
            .events
            .account_connection(self.deps.account, state);
    }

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
        idle: IdleTiming::default(),
    }
}
