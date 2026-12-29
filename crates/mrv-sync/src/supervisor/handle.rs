//! Talking to a running supervisor.
use mrv_types::{AccountId, AccountStatus, CancelToken};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;

use crate::{AccountSyncReport, FolderSyncStats, RefreshReport, SyncError, SyncFolder};

/// What a supervisor can be asked to do.
pub enum SyncCommand {
    /// List the server's folders again and reconcile. The reply says what
    /// happened; dropping the sender is fine.
    RefreshFolders {
        reply: Option<oneshot::Sender<Result<RefreshReport, SyncError>>>,
    },
    /// A full pass now: folders, then every folder's messages (9.9.1).
    SyncNow {
        reply: Option<oneshot::Sender<Result<AccountSyncReport, SyncError>>>,
    },
    /// The UI opened this folder (`None`: one of another account, or
    /// none); it is probed now and every `sync.visible_folder_interval_s`.
    VisibleFolderChanged(Option<mrv_types::FolderId>),
    /// The computer woke from sleep: poll everything now (10.3.4).
    Resumed,
    /// The folders with these server names, as NOTIFY reported them
    /// (10.2.5).
    SyncPaths {
        paths: Vec<String>,
        reply: Option<oneshot::Sender<Result<AccountSyncReport, SyncError>>>,
    },
    /// One folder now, as the IDLE loop asks after a change (10.1.6).
    SyncFolder {
        folder: SyncFolder,
        reply: Option<oneshot::Sender<Result<FolderSyncStats, SyncError>>>,
    },
}

/// The last reported state and the error behind it, if any.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatusReport {
    pub status: AccountStatus,
    pub error: Option<String>,
    /// The folder being synced right now.
    pub current: Option<String>,
    /// Unix seconds of the last completed pass.
    pub last_sync_at: Option<i64>,
}

/// The handle to one account's supervisor. Dropping it stops the task.
pub struct SupervisorHandle {
    pub(crate) account: AccountId,
    /// The account's server, shared with the body and prefetch services.
    pub(crate) backend: std::sync::Arc<dyn crate::MailBackend>,
    pub(crate) commands: mpsc::Sender<SyncCommand>,
    pub(crate) status: watch::Receiver<StatusReport>,
    pub(crate) cancel: CancelToken,
    pub(crate) task: JoinHandle<()>,
    /// The `OAuth2` token refresher, for accounts that have one.
    pub(crate) refresher: Option<JoinHandle<()>>,
}

/// A way to ask a supervisor for work without holding its handle: cheap
/// to clone, usable while the handle sits behind a lock.
#[derive(Clone)]
pub struct SyncRequester {
    commands: mpsc::Sender<SyncCommand>,
}

impl SyncRequester {
    /// Queues `command` without waiting for room or for its outcome;
    /// `false` when the queue is full or the supervisor is gone.
    #[must_use]
    pub fn request(&self, command: SyncCommand) -> bool {
        self.commands.try_send(command).is_ok()
    }

    /// Asks for a folder refresh and waits for its outcome.
    ///
    /// # Errors
    ///
    /// What the refresh failed with, or `Backend(Protocol)` when the
    /// supervisor is gone.
    pub async fn refresh_folders(&self) -> Result<RefreshReport, SyncError> {
        let (reply, answer) = oneshot::channel();
        let command = SyncCommand::RefreshFolders { reply: Some(reply) };
        let gone = || crate::BackendError::Protocol("the account supervisor stopped".into());
        self.commands.send(command).await.map_err(|_| gone())?;
        answer.await.map_err(|_| gone())?
    }

    /// Asks for a full sync pass now and waits for its outcome.
    ///
    /// # Errors
    ///
    /// As [`SyncRequester::refresh_folders`].
    pub async fn sync_now(&self) -> Result<AccountSyncReport, SyncError> {
        let (reply, answer) = oneshot::channel();
        let command = SyncCommand::SyncNow { reply: Some(reply) };
        let gone = || crate::BackendError::Protocol("the account supervisor stopped".into());
        self.commands.send(command).await.map_err(|_| gone())?;
        answer.await.map_err(|_| gone())?
    }
}

impl SupervisorHandle {
    /// The account's server, for fetches outside the supervisor's loop.
    #[must_use]
    pub fn backend(&self) -> std::sync::Arc<dyn crate::MailBackend> {
        std::sync::Arc::clone(&self.backend)
    }

    #[must_use]
    pub fn account(&self) -> AccountId {
        self.account
    }

    /// A requester for this supervisor.
    #[must_use]
    pub fn requester(&self) -> SyncRequester {
        SyncRequester {
            commands: self.commands.clone(),
        }
    }

    /// Asks for a folder refresh and waits for its outcome.
    ///
    /// # Errors
    ///
    /// As [`SyncRequester::refresh_folders`].
    pub async fn refresh_folders(&self) -> Result<RefreshReport, SyncError> {
        self.requester().refresh_folders().await
    }

    /// The state last reported.
    #[must_use]
    pub fn status(&self) -> StatusReport {
        self.status.borrow().clone()
    }

    /// Waits until the status is `wanted`, or the supervisor stops.
    pub async fn wait_for(&self, wanted: AccountStatus) -> bool {
        let mut status = self.status.clone();
        loop {
            if status.borrow().status == wanted {
                return true;
            }
            if status.changed().await.is_err() {
                return false;
            }
        }
    }
}

impl Drop for SupervisorHandle {
    fn drop(&mut self) {
        self.cancel.cancel();
        self.task.abort();
        if let Some(refresher) = &self.refresher {
            refresher.abort();
        }
    }
}
