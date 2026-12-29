//! The per-account task: connect, list the folders, then poll: probe the
//! folders with `STATUS` and sync those that changed, on each `SyncNow`
//! (F5), after a resume, and every `server.check_every_minutes` with
//! jitter (10.2.4); the folder open in the UI more often; one folder on
//! each `SyncFolder` from the IDLE loop it keeps running beside it
//! (10.1.6); report the state throughout (`nsImapIncomingServer`'s biff
//! timer and `GetNewMessages`).
use std::sync::Arc;

use mrv_accounts::{TokenManager, spawn_refresher};
use mrv_net::Connectivity;
use mrv_store::Store;
use mrv_types::{AccountId, AccountStatus, AdaptiveSize, CancelToken, ConnectionState};
use tokio::sync::{mpsc, watch};

use super::backoff::Backoff;
use super::connection_state::SupervisorInput;
use super::cycle::{Work, answer};
use super::handle::{StatusReport, SupervisorHandle, SyncCommand};
use super::poll_clock::PollClock;
use super::progress_throttle::ThrottledEvents;
use super::push_task::PushSlot;
use super::transitions::network_change;
use crate::{IdleTiming, MailBackend, SyncError, SyncEvents};

/// What one supervisor works with.
pub struct SupervisorDeps {
    pub account: AccountId,
    pub backend: Arc<dyn MailBackend>,
    pub store: Arc<Store>,
    pub events: Arc<dyn SyncEvents>,
    /// Set for an `OAuth2` account: the supervisor keeps its token fresh.
    pub token_manager: Option<Arc<TokenManager>>,
    /// The network state (10.3.3); `None` counts as always online.
    pub connectivity: Option<watch::Receiver<Connectivity>>,
}

/// Timings, shorter in tests.
#[derive(Debug, Clone, Copy)]
pub struct SupervisorConfig {
    pub backoff: Backoff,
    /// How many commands may wait.
    pub queue: usize,
    /// The IDLE loop's waits (10.1.5).
    pub idle: IdleTiming,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            backoff: Backoff::default(),
            queue: 16,
            idle: IdleTiming::default(),
        }
    }
}

/// The task behind a [`SupervisorHandle`].
pub struct AccountSupervisor {
    pub(super) deps: SupervisorDeps,
    pub(super) events: Arc<ThrottledEvents>,
    pub(super) commands: mpsc::Receiver<SyncCommand>,
    /// For the IDLE loop's requests; weak, so it never keeps the queue open.
    own_commands: mpsc::WeakSender<SyncCommand>,
    pub(super) status: watch::Sender<StatusReport>,
    cancel: CancelToken,
    pub(super) backoff: Backoff,
    pub(super) sizes: AdaptiveSize,
    pub(super) push: PushSlot,
    /// When the next polls are due, and the folder open in the UI.
    pub(super) clock: PollClock,
    /// Where the connection stands (10.3.5).
    pub(super) state: ConnectionState,
    pub(super) network: watch::Receiver<Connectivity>,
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
        let network = deps
            .connectivity
            .clone()
            .unwrap_or_else(|| watch::channel(Connectivity::Online).1);
        let supervisor = Self {
            deps,
            events,
            commands: receiver,
            own_commands: commands.downgrade(),
            status,
            cancel: cancel.clone(),
            backoff: config.backoff,
            sizes: AdaptiveSize::headers(),
            push: PushSlot::new(config.backoff, config.idle),
            clock: PollClock::new(),
            state: ConnectionState::Connecting,
            network,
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
        let mut work = if self.is_offline() {
            self.apply(SupervisorInput::NetworkLost);
            Work::Offline
        } else {
            Work::Full(None)
        };
        while !self.cancel.is_cancelled() {
            let next = if matches!(work, Work::Offline) {
                self.offline().await
            } else {
                match self.cycle(work).await {
                    Ok(()) => self.online().await,
                    Err(error) => self.failed(&error).await,
                }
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
            Work::Full(reply) => answer(reply, self.full_pass().await),
            Work::Visible => self.visible_pass().await.map(drop),
            Work::Paths(paths, reply) => answer(reply, self.paths_pass(&paths).await),
            Work::Focus(folder) => self.focus(folder).await,
            Work::Folder(folder, reply) => answer(reply, self.folder_pass(&folder).await),
            Work::Resume => {
                self.push.restart();
                self.deps.backend.reconnect();
                self.backoff.reset();
                self.full_pass().await.map(drop)
            }
            Work::Wake | Work::Offline => Ok(()),
        }
    }

    // ANCHOR: online
    /// Online until a command arrives, a poll is due, the IDLE loop stops
    /// or is due to start again, or the network goes; `None` when the
    /// handle is gone.
    async fn online(&mut self) -> Option<Work> {
        let error = self.status.borrow().error.clone();
        self.report(AccountStatus::Online, error.as_deref());
        let push = self.push.ensure(&self.deps, &self.own_commands).await;
        self.apply(SupervisorInput::PassSucceeded {
            push: push == ConnectionState::Idle,
        });
        let (due, tick) = self.clock.next();
        let wake = self.push.wake_at().map_or(due, |at| at.min(due));
        let lost = tokio::select! {
            command = self.commands.recv() => return command.map(Work::from),
            () = tokio::time::sleep_until(wake), if wake < due => return Some(Work::Wake),
            () = tokio::time::sleep_until(due) => return Some(Work::due(tick)),
            () = self.push.ended() => None,
            now = network_change(&mut self.network) => Some(now),
        };
        match lost {
            // A lost IDLE connection: reconnect, and a full pass finds out
            // whether the server is still there.
            None => {
                self.apply(SupervisorInput::IdleLost);
                Some(Work::Full(None))
            }
            Some(now) => Some(self.network_changed(now)),
        }
    }
    // ANCHOR_END: online

    pub(super) fn connection(&self, state: ConnectionState) {
        self.deps
            .events
            .account_connection(self.deps.account, state);
    }

    pub(super) fn report(&self, status: AccountStatus, error: Option<&str>) {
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
        backoff: Backoff::new(
            std::time::Duration::from_millis(20),
            std::time::Duration::from_millis(100),
        ),
        queue: 4,
        idle: IdleTiming::default(),
    }
}
