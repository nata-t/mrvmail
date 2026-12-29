//! What one turn of the supervisor loop was asked to do, and how its
//! outcome reaches the caller who asked.
use tokio::sync::oneshot;

use super::handle::SyncCommand;
use mrv_types::FolderId;

use crate::{AccountSyncReport, FolderSyncStats, PollTick, RefreshReport, SyncError, SyncFolder};

/// What a cycle was asked to do, and whom to tell.
pub(super) enum Work {
    Full(Option<oneshot::Sender<Result<AccountSyncReport, SyncError>>>),
    FoldersOnly(Option<oneshot::Sender<Result<RefreshReport, SyncError>>>),
    Folder(
        SyncFolder,
        Option<oneshot::Sender<Result<FolderSyncStats, SyncError>>>,
    ),
    /// Folders by server name, from NOTIFY (10.2.5).
    Paths(
        Vec<String>,
        Option<oneshot::Sender<Result<AccountSyncReport, SyncError>>>,
    ),
    /// Probe the folder open in the UI (10.2.4).
    Visible,
    /// The UI opened this folder, or one of another account.
    Focus(Option<FolderId>),
    /// The computer woke: fresh connections, then poll everything.
    Resume,
    /// Nothing to sync: wake up to start the push loop again.
    Wake,
    /// The network is gone: wait for it (10.3.5).
    Offline,
}

impl Work {
    /// The work a due poll asks for.
    pub(super) fn due(tick: PollTick) -> Self {
        match tick {
            PollTick::All => Self::Full(None),
            PollTick::Visible => Self::Visible,
        }
    }
}

impl From<SyncCommand> for Work {
    fn from(command: SyncCommand) -> Self {
        match command {
            SyncCommand::RefreshFolders { reply } => Self::FoldersOnly(reply),
            SyncCommand::SyncNow { reply } => Self::Full(reply),
            SyncCommand::SyncFolder { folder, reply } => Self::Folder(folder, reply),
            SyncCommand::VisibleFolderChanged(folder) => Self::Focus(folder),
            SyncCommand::SyncPaths { paths, reply } => Self::Paths(paths, reply),
            // After a suspend every connection may be dead: check it all.
            SyncCommand::Resumed => Self::Resume,
        }
    }
}

/// Sends the outcome to whoever asked and keeps the error for the loop.
pub(super) fn answer<T>(
    reply: Option<oneshot::Sender<Result<T, SyncError>>>,
    result: Result<T, SyncError>,
) -> Result<(), SyncError> {
    match result {
        Ok(value) => {
            if let Some(reply) = reply {
                let _ = reply.send(Ok(value));
            }
            Ok(())
        }
        Err(error) => {
            if let Some(reply) = reply {
                let _ = reply.send(Err(describe(&error)));
            }
            Err(error)
        }
    }
}

/// Errors aren't `Clone`; the waiting caller gets the same text in a new
/// `Protocol` error.
pub(super) fn describe(error: &SyncError) -> SyncError {
    SyncError::Backend(crate::BackendError::Protocol(error.to_string()))
}
