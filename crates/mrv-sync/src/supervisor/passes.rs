//! The work of one supervisor cycle: a folder refresh, a full pass, or one
//! folder for the IDLE loop, with the current folder shown in the status.
use std::sync::Arc;

use mrv_types::FolderId;

use super::account_supervisor::AccountSupervisor;
use super::sync_loop::{AccountSyncReport, SyncPass, sync_folders, sync_one, synced_folders};

/// The poll interval while NOTIFY covers the other folders (10.2.5).
const NOTIFY_POLL: std::time::Duration = std::time::Duration::from_mins(30);
use crate::{
    FolderSyncStats, PollSettings, PollTargetInput, PollTick, RefreshReport, SyncError, SyncEvents,
    SyncFolder, poll_account, refresh_folders,
};

impl AccountSupervisor {
    pub(super) async fn refresh(&self) -> Result<RefreshReport, SyncError> {
        let deps = &self.deps;
        let events = self.events.as_ref();
        refresh_folders(deps.backend.as_ref(), &deps.store, deps.account, events).await
    }

    // ANCHOR: full_pass
    /// An `All` poll (10.2.4): the folders listed again, then every folder
    /// probed and the changed ones synced, with the current folder shown
    /// in the status. The next one is scheduled from when this one ended.
    pub(super) async fn full_pass(&mut self) -> Result<AccountSyncReport, SyncError> {
        let report = self.poll_pass(PollTick::All).await;
        self.status.send_modify(|status| {
            status.last_sync_at = Some(mrv_mailbox::unix_now());
            if let Ok(report) = &report {
                status.error = report.failed.first().map(|(_, text)| text.clone());
            }
        });
        report
    }
    // ANCHOR_END: full_pass

    /// The UI opened `folder`: kept, and probed now, when it is one of
    /// this account's synced folders; forgotten otherwise.
    pub(super) async fn focus(&mut self, folder: Option<FolderId>) -> Result<(), SyncError> {
        let folders = synced_folders(&self.deps.store, self.deps.account).await?;
        let own = folder.filter(|id| folders.iter().any(|f| f.id == *id));
        self.clock.set_visible(own);
        Ok(())
    }

    /// The folders NOTIFY named, synced without a probe: the server just
    /// said they changed.
    pub(super) async fn paths_pass(
        &mut self,
        paths: &[String],
    ) -> Result<AccountSyncReport, SyncError> {
        let mut folders = synced_folders(&self.deps.store, self.deps.account).await?;
        folders.retain(|folder| paths.contains(&folder.path));
        let current = self.current_setter();
        let events: Arc<dyn SyncEvents> = Arc::clone(&self.events) as Arc<dyn SyncEvents>;
        let mut pass = SyncPass {
            store: &self.deps.store,
            account: self.deps.account,
            events: events.as_ref(),
            sizes: &mut self.sizes,
            current: &current,
        };
        sync_folders(self.deps.backend.as_ref(), &mut pass, folders).await
    }

    /// The folder open in the UI, probed on its own interval.
    pub(super) async fn visible_pass(&mut self) -> Result<AccountSyncReport, SyncError> {
        self.poll_pass(PollTick::Visible).await
    }

    async fn poll_pass(&mut self, tick: PollTick) -> Result<AccountSyncReport, SyncError> {
        let mut settings = PollSettings::load(&self.deps.store, self.deps.account).await?;
        // NOTIFY reports the other folders; polling is only a safety net.
        if self.push.idle_folder().is_some() && self.deps.backend.push_covers_other_folders() {
            settings.check_interval = settings.check_interval.max(NOTIFY_POLL);
        }
        let input = PollTargetInput {
            tick,
            idle_folder: self.push.idle_folder(),
            visible_folder: self.clock.visible(),
        };
        let current = self.current_setter();
        let events: Arc<dyn SyncEvents> = Arc::clone(&self.events) as Arc<dyn SyncEvents>;
        let mut pass = SyncPass {
            store: &self.deps.store,
            account: self.deps.account,
            events: events.as_ref(),
            sizes: &mut self.sizes,
            current: &current,
        };
        let report = poll_account(self.deps.backend.as_ref(), &mut pass, input, &settings).await;
        match tick {
            PollTick::All => self.clock.after_all(&settings),
            PollTick::Visible => self.clock.after_visible(&settings),
        }
        report
    }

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
        let started = std::time::Instant::now();
        let synced = sync_one(self.deps.backend.as_ref(), &mut pass, folder).await;
        let added = synced.as_ref().map_or(0, |stats| stats.added);
        let ms = started.elapsed().as_millis();
        tracing::info!(path = %folder.path, added, ms, "synced the folder IDLE reported");
        synced
    }

    /// Puts the folder being synced into the status.
    fn current_setter(&self) -> impl Fn(Option<&str>) + Sync + use<> {
        let status = self.status.clone();
        move |path: Option<&str>| {
            status.send_modify(|report| report.current = path.map(str::to_owned));
        }
    }
}
