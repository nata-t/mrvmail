use std::sync::Arc;

use jiff::tz::TimeZone;

use mrv_store::{
    AccountKind, BlobStore, NewAccount, NewFolder, ReadPool, Store, WriterHandle, find_folder,
    find_local_account, insert_account, insert_folder,
};
use mrv_types::{AccountId, FolderFlags, FolderId, FolderNode};

use crate::{
    LiveViews, MailboxError, MailboxEvents, RebuildReport, ThreadingPrefs, ViewAwareEvents,
    ViewChanges, rebuild_threads,
};

/// The account every import goes into, as Thunderbird names it.
pub const LOCAL_FOLDERS: &str = "Local Folders";

/// One folder to make sure of: created if missing, reused if present.
#[derive(Debug, Clone)]
pub struct FolderSpec {
    pub parent: Option<FolderId>,
    pub name: String,
    pub flags: FolderFlags,
    pub sort_order: Option<i64>,
}

/// Mail in the local store: the entry point the core, the importer and
/// later the sync engine share.
#[derive(Clone)]
pub struct MailboxService {
    store: Arc<Store>,
    events: Arc<dyn MailboxEvents>,
    views: Arc<LiveViews>,
}

impl MailboxService {
    /// Wires the store and the event sink. Open views follow new mail: the
    /// events this service hands out also refresh matching views.
    #[must_use]
    pub fn new(store: Arc<Store>, events: Arc<dyn MailboxEvents>) -> Self {
        let views = Arc::new(LiveViews::new(store.readers().clone(), TimeZone::system()));
        let changes = Arc::new(ViewChanges::new(Arc::clone(&views), Arc::clone(&events)));
        let events = Arc::new(ViewAwareEvents {
            inner: events,
            changes,
        });
        Self {
            store,
            events,
            views,
        }
    }

    /// The sidebar's folder tree, one root per account. Local Folders always
    /// exists, as in Thunderbird, so a new profile shows it empty.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read or written.
    pub async fn list_folders(&self) -> Result<Vec<FolderNode>, MailboxError> {
        self.ensure_local_account().await?;
        Ok(self
            .store
            .readers()
            .read(crate::folders::account_trees)
            .await?)
    }

    /// Open message lists: open, page through, update and close them.
    #[must_use]
    pub fn views(&self) -> &Arc<LiveViews> {
        &self.views
    }

    #[must_use]
    pub fn writer(&self) -> &WriterHandle {
        self.store.writer()
    }

    /// The store's read pool, for queries outside the open views.
    #[must_use]
    pub fn readers(&self) -> &ReadPool {
        self.store.readers()
    }

    #[must_use]
    pub fn blobs(&self) -> &BlobStore {
        self.store.blobs()
    }

    #[must_use]
    pub fn events(&self) -> &dyn MailboxEvents {
        self.events.as_ref()
    }

    /// The threading settings, read fresh each time so a change applies to
    /// the next import.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the settings can't be read.
    pub async fn threading_prefs(&self) -> Result<ThreadingPrefs, MailboxError> {
        Ok(self.store.readers().read(ThreadingPrefs::load).await?)
    }

    /// Re-threads every message of `account` from scratch with the current
    /// threading settings (`mrv threads rebuild`).
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read or written.
    pub async fn rebuild_threads(&self, account: AccountId) -> Result<RebuildReport, MailboxError> {
        let report = self
            .writer()
            .write(move |tx| rebuild_threads(tx, account, &ThreadingPrefs::load(tx)?))
            .await?;
        Ok(report)
    }

    // ANCHOR: ensure_local_account
    /// The "Local Folders" account, created on first use.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be written.
    pub async fn ensure_local_account(&self) -> Result<AccountId, MailboxError> {
        let id = self
            .writer()
            .write(|tx| {
                if let Some(id) = find_local_account(tx)? {
                    return Ok(id);
                }
                let account = NewAccount {
                    kind: AccountKind::Local,
                    display_name: LOCAL_FOLDERS,
                    email: None,
                    created_at: unix_now(),
                };
                insert_account(tx, &account)
            })
            .await?;
        Ok(id)
    }
    // ANCHOR_END: ensure_local_account

    /// The folder `spec` names, created if it doesn't exist yet. An existing
    /// folder keeps its flags.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be written.
    pub async fn ensure_folder(
        &self,
        account: AccountId,
        spec: FolderSpec,
    ) -> Result<FolderId, MailboxError> {
        let id = self
            .writer()
            .write(move |tx| {
                if let Some(id) = find_folder(tx, account, spec.parent, &spec.name)? {
                    return Ok(id);
                }
                let new = NewFolder {
                    account_id: account,
                    parent_id: spec.parent,
                    name: &spec.name,
                    flags: spec.flags,
                    sort_order: spec.sort_order,
                };
                insert_folder(tx, &new)
            })
            .await?;
        Ok(id)
    }
}

/// Seconds since the Unix epoch; a clock before 1970 reads as 0.
#[must_use]
pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
