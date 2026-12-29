//! The account's IDLE loop, run beside the supervisor (10.1.6). It starts
//! when `imap.use_idle` is on (default, `mail.server.default.use_idle`) and
//! the server lists IDLE; otherwise the account is polled. A loop that
//! fails is started again after a growing wait.
use std::sync::Arc;
use std::time::Duration;

use mrv_accounts::AccountSettings;
use mrv_imap::CapabilityFlags;
use mrv_store::{SettingScope, list_settings};
use mrv_types::{ConnectionState, FolderFlags, FolderId};
use tokio::sync::mpsc::WeakSender;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::account_supervisor::SupervisorDeps;
use super::backoff::Backoff;
use super::handle::SyncCommand;
use crate::folder_sync::LocalFolder;
use crate::{
    BackendError, FolderSyncer, IdleLoopCtx, IdleLoopEnd, IdleTiming, SyncError, SyncFolder,
    run_idle_loop,
};

/// A loop that lasted this long was healthy: its failure starts the
/// backoff over.
const HEALTHY: Duration = Duration::from_mins(1);

/// Where the account's push stands.
enum Slot {
    Off,
    Running {
        task: PushTask,
        since: Instant,
        folder: FolderId,
    },
    /// No IDLE for this account: it is polled.
    Unsupported,
    /// The loop failed; it starts again at this time.
    Waiting(Instant),
}

/// The running loop; dropping it stops the loop.
struct PushTask {
    shutdown: CancellationToken,
    task: JoinHandle<IdleLoopEnd>,
}

impl Drop for PushTask {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

/// The supervisor's view of its push loop.
pub(super) struct PushSlot {
    slot: Slot,
    backoff: Backoff,
    timing: IdleTiming,
}

impl PushSlot {
    pub(super) fn new(backoff: Backoff, timing: IdleTiming) -> Self {
        Self {
            slot: Slot::Off,
            backoff,
            timing,
        }
    }

    // ANCHOR: ensure_push
    /// Starts the loop unless it runs, can't run, or waits to retry; says
    /// how the account is kept current now.
    pub(super) async fn ensure(
        &mut self,
        deps: &SupervisorDeps,
        commands: &WeakSender<SyncCommand>,
    ) -> ConnectionState {
        match &self.slot {
            Slot::Running { .. } => return ConnectionState::Idle,
            Slot::Unsupported => return ConnectionState::Polling,
            Slot::Waiting(at) if Instant::now() < *at => return ConnectionState::Polling,
            Slot::Off | Slot::Waiting(_) => {}
        }
        match start(deps, commands, self.timing).await {
            Ok(Some((task, folder))) => {
                let since = Instant::now();
                self.slot = Slot::Running {
                    task,
                    since,
                    folder,
                };
                ConnectionState::Idle
            }
            Ok(None) => {
                self.slot = Slot::Unsupported;
                ConnectionState::Polling
            }
            Err(error) => {
                tracing::warn!(%error, "couldn't start IDLE; polling until the next try");
                self.retry_later();
                ConnectionState::Polling
            }
        }
    }
    // ANCHOR_END: ensure_push

    /// Returns when a running loop ends, never otherwise; safe to drop.
    pub(super) async fn ended(&mut self) {
        let Slot::Running { task, since, .. } = &mut self.slot else {
            return std::future::pending().await;
        };
        let end = (&mut task.task).await.unwrap_or_else(|join| {
            IdleLoopEnd::Failed(SyncError::Backend(BackendError::Protocol(join.to_string())))
        });
        let ran = since.elapsed();
        match end {
            IdleLoopEnd::Unsupported => self.slot = Slot::Unsupported,
            IdleLoopEnd::Shutdown => self.slot = Slot::Off,
            IdleLoopEnd::Failed(error) => {
                tracing::info!(%error, ?ran, "the IDLE loop stopped; starting it again later");
                if ran >= HEALTHY {
                    self.backoff.reset();
                }
                self.retry_later();
            }
        }
    }

    /// The folder held in IDLE, which polls skip.
    pub(super) fn idle_folder(&self) -> Option<FolderId> {
        match self.slot {
            Slot::Running { folder, .. } => Some(folder),
            _ => None,
        }
    }

    /// When a stopped loop is due to start again.
    pub(super) fn wake_at(&self) -> Option<Instant> {
        match self.slot {
            Slot::Waiting(at) => Some(at),
            _ => None,
        }
    }

    fn retry_later(&mut self) {
        let wait = self.backoff.next_delay(&mut rand::rng());
        self.slot = Slot::Waiting(Instant::now() + wait);
    }
}

/// The loop on the account's Inbox, or `None` when the account shouldn't
/// or can't idle.
async fn start(
    deps: &SupervisorDeps,
    commands: &WeakSender<SyncCommand>,
    timing: IdleTiming,
) -> Result<Option<(PushTask, FolderId)>, SyncError> {
    let Some(folder) = idle_folder(deps).await? else {
        return Ok(None);
    };
    if !deps
        .backend
        .capabilities()
        .await?
        .has(CapabilityFlags::IDLE)
    {
        return Ok(None);
    }
    let id = folder.id;
    let ctx = IdleLoopCtx {
        backend: Arc::clone(&deps.backend),
        folder,
        syncer: Arc::new(SupervisorSyncer(commands.clone())),
        timing,
    };
    let shutdown = CancellationToken::new();
    let task = tokio::spawn(run_idle_loop(ctx, shutdown.clone()));
    Ok(Some((PushTask { shutdown, task }, id)))
}

/// The Inbox, when `imap.use_idle` is on.
async fn idle_folder(deps: &SupervisorDeps) -> Result<Option<SyncFolder>, SyncError> {
    let account = deps.account;
    let found = deps
        .store
        .readers()
        .read(move |conn| {
            let stored = list_settings(conn, &SettingScope::Account(account))?;
            if !AccountSettings::from_stored(&stored).use_idle {
                return Ok(None);
            }
            let folders = LocalFolder::load_all(conn, account)?;
            Ok(folders
                .into_iter()
                .find(|f| f.flags.contains(FolderFlags::INBOX)))
        })
        .await?;
    Ok(found.and_then(|inbox| {
        Some(SyncFolder {
            id: inbox.id,
            account,
            path: inbox.remote_path?,
        })
    }))
}

/// Asks the supervisor for each sync, through a weak sender so the loop
/// never keeps a stopped supervisor's queue open.
struct SupervisorSyncer(WeakSender<SyncCommand>);

#[async_trait::async_trait]
impl FolderSyncer for SupervisorSyncer {
    async fn sync_folder(&self, folder: &SyncFolder) -> Result<(), SyncError> {
        let gone = || BackendError::Protocol("the account supervisor stopped".into());
        let commands = self.0.upgrade().ok_or_else(gone)?;
        let (reply, answer) = tokio::sync::oneshot::channel();
        let folder = folder.clone();
        let command = SyncCommand::SyncFolder {
            folder,
            reply: Some(reply),
        };
        commands.send(command).await.map_err(|_| gone())?;
        drop(commands);
        answer.await.map_err(|_| gone())?.map(|_| ())
    }

    async fn sync_paths(&self, paths: Vec<String>) -> Result<(), SyncError> {
        let gone = || BackendError::Protocol("the account supervisor stopped".into());
        let commands = self.0.upgrade().ok_or_else(gone)?;
        let (reply, answer) = tokio::sync::oneshot::channel();
        let command = SyncCommand::SyncPaths {
            paths,
            reply: Some(reply),
        };
        commands.send(command).await.map_err(|_| gone())?;
        drop(commands);
        answer.await.map_err(|_| gone())?.map(|_| ())
    }
}
