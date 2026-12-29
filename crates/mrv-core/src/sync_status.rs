//! The sync engine's Phase 9 face: every account's state for the footer,
//! "Sync now", one folder on request, and the servers the body and
//! prefetch services fetch through.
use std::sync::Arc;

use mrv_mailbox::PrepareContext;
use mrv_sync::{
    AccountSyncReport, BackendSource, FolderSyncStats, MailBackend, SupervisorHandle, SyncContext,
    SyncFolder, sync_folder,
};
use mrv_types::{AccountId, AccountSyncStatus, AdaptiveSize, FolderId};

use crate::{CoreError, SyncService};

impl SyncService {
    // ANCHOR: status_all
    /// Every running account's sync state, for the status footer and
    /// popover (9.9.1).
    #[must_use]
    pub fn status_all(&self) -> Vec<AccountSyncStatus> {
        let mut statuses: Vec<AccountSyncStatus> = self
            .lock()
            .values()
            .map(|handle| {
                let report = handle.status();
                AccountSyncStatus {
                    account: handle.account(),
                    state: report.status,
                    current: report.current,
                    last_sync_at: report.last_sync_at,
                    last_error: report.error,
                }
            })
            .collect();
        statuses.sort_by_key(|status| status.account);
        statuses
    }
    // ANCHOR_END: status_all

    /// "Sync now": a full pass over the account's folders, awaited.
    ///
    /// # Errors
    ///
    /// [`CoreError::Accounts`] for an account with no supervisor,
    /// [`CoreError::Sync`] when the pass fails.
    pub async fn sync_now(&self, account: AccountId) -> Result<AccountSyncReport, CoreError> {
        let requester = self.lock().get(&account).map(SupervisorHandle::requester);
        let Some(requester) = requester else {
            return Err(mrv_accounts::AccountsError::UnknownAccount(account).into());
        };
        Ok(requester.sync_now().await?)
    }

    /// One folder synced right now through the account's server, for
    /// `mrv sync folder --stats`; the supervisor isn't involved.
    ///
    /// # Errors
    ///
    /// [`CoreError::Accounts`] for an account with no supervisor or no such
    /// folder, [`CoreError::Sync`] when the sync fails.
    pub async fn sync_folder(
        &self,
        account: AccountId,
        path: &str,
    ) -> Result<FolderSyncStats, CoreError> {
        if !self.lock().contains_key(&account) {
            let handle = self.start(account).await?;
            self.lock().insert(account, handle);
        }
        let backend = self
            .backend(account)
            .ok_or(mrv_accounts::AccountsError::UnknownAccount(account))?;
        let folder = self.folder_by_path(account, path).await?;
        let prepare = PrepareContext {
            localized_re: Vec::new(),
            received_at: mrv_mailbox::unix_now(),
        };
        let mut sizes = AdaptiveSize::headers();
        let mut cx = SyncContext {
            events: &self.events,
            prepare: &prepare,
            sizes: &mut sizes,
        };
        Ok(sync_folder(backend.as_ref(), &self.store, &folder, &mut cx).await?)
    }

    async fn folder_by_path(
        &self,
        account: AccountId,
        path: &str,
    ) -> Result<SyncFolder, CoreError> {
        let wanted = path.to_owned();
        let found: Option<FolderId> = self
            .store
            .readers()
            .read(move |conn| {
                let folders = mrv_store::list_remote_folders(conn, account)?;
                Ok(folders
                    .into_iter()
                    .find(|f| f.remote_path.as_deref() == Some(wanted.as_str()))
                    .map(|f| f.id))
            })
            .await?;
        let id = found.ok_or(mrv_accounts::AccountsError::UnknownAccount(account))?;
        Ok(SyncFolder {
            id,
            account,
            path: path.to_owned(),
        })
    }
}

/// The body and prefetch services fetch through the running supervisors'
/// servers; an account without one isn't connected.
impl BackendSource for SyncService {
    fn backend(&self, account: AccountId) -> Option<Arc<dyn MailBackend>> {
        self.lock().get(&account).map(SupervisorHandle::backend)
    }
}
