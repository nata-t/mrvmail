//! What one turn of the supervisor loop was asked to do, and how its
//! outcome reaches the caller who asked.
use tokio::sync::oneshot;

use super::handle::SyncCommand;
use crate::{AccountSyncReport, FolderSyncStats, RefreshReport, SyncError, SyncFolder};

/// What a cycle was asked to do, and whom to tell.
pub(super) enum Work {
    Full(Option<oneshot::Sender<Result<AccountSyncReport, SyncError>>>),
    FoldersOnly(Option<oneshot::Sender<Result<RefreshReport, SyncError>>>),
    Folder(
        SyncFolder,
        Option<oneshot::Sender<Result<FolderSyncStats, SyncError>>>,
    ),
    /// Nothing to sync: wake up to start the push loop again.
    Wake,
}

impl From<SyncCommand> for Work {
    fn from(command: SyncCommand) -> Self {
        match command {
            SyncCommand::RefreshFolders { reply } => Self::FoldersOnly(reply),
            SyncCommand::SyncNow { reply } => Self::Full(reply),
            SyncCommand::SyncFolder { folder, reply } => Self::Folder(folder, reply),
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
