//! The IDLE loop's way to ask its supervisor for syncs (10.1.6, 10.2.5).
use tokio::sync::mpsc::WeakSender;

use super::handle::SyncCommand;
use crate::{BackendError, FolderSyncer, SyncError, SyncFolder};

/// Asks the supervisor for each sync, through a weak sender so the loop
/// never keeps a stopped supervisor's queue open.
pub(super) struct SupervisorSyncer(WeakSender<SyncCommand>);

impl SupervisorSyncer {
    pub(super) fn new(commands: WeakSender<SyncCommand>) -> Self {
        Self(commands)
    }
}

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
