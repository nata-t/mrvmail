//! The work of one supervisor cycle: a folder refresh, a full pass, or one
//! folder for the IDLE loop, with the current folder shown in the status.
use std::sync::Arc;
use std::time::Duration;

use mrv_store::{SettingScope, get_setting};

use super::account_supervisor::AccountSupervisor;
use super::sync_loop::{AccountSyncReport, SyncPass, sync_account, sync_one};
use crate::{FolderSyncStats, RefreshReport, SyncError, SyncEvents, SyncFolder, refresh_folders};

impl AccountSupervisor {
    pub(super) async fn refresh(&self) -> Result<RefreshReport, SyncError> {
        let deps = &self.deps;
        let events = self.events.as_ref();
        refresh_folders(deps.backend.as_ref(), &deps.store, deps.account, events).await
    }

    // ANCHOR: full_pass
    /// Folders, then every folder's messages, with the current folder
    /// shown in the status while it runs.
    pub(super) async fn full_pass(&mut self) -> Result<AccountSyncReport, SyncError> {
        let current = self.current_setter();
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

    /// One folder, for the IDLE loop (10.1.6).
    pub(super) async fn folder_pass(
        &mut self,
        folder: &SyncFolder,
    ) -> Result<FolderSyncStats, SyncError> {
        let current = self.current_setter();
        let events: Arc<dyn SyncEvents> = Arc::clone(&self.events) as Arc<dyn SyncEvents>;
        let mut pass = SyncPass {
            store: &self.deps.store,
            account: self.deps.account,
            events: events.as_ref(),
            sizes: &mut self.sizes,
            current: &current,
        };
        sync_one(self.deps.backend.as_ref(), &mut pass, folder).await
    }

    /// Puts the folder being synced into the status.
    fn current_setter(&self) -> impl Fn(Option<&str>) + Sync + use<> {
        let status = self.status.clone();
        move |path: Option<&str>| {
            status.send_modify(|report| report.current = path.map(str::to_owned));
        }
    }

    /// `server.check_every_minutes`, read each time so a change applies at
    /// the next wait.
    pub(super) async fn interval(&self) -> Duration {
        let account = self.deps.account;
        let key = "server.check_every_minutes";
        let minutes = self
            .deps
            .store
            .readers()
            .read(move |conn| get_setting(conn, &SettingScope::Account(account), key))
            .await
            .ok()
            .flatten()
            .and_then(|text| text.trim().parse::<u64>().ok());
        minutes.map_or(self.default_interval, |m| {
            Duration::from_secs(m.max(1) * 60)
        })
    }
}
