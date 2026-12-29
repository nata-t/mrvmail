//! One pass over an account: the folders listed again, then every synced
//! folder brought up to date, Inbox first, then the others in prefetch
//! order (`nsImapIncomingServer::PerformBiff` checks the Inbox; Thunderbird
//! updates the other folders as they are opened, we keep them all current).
use std::sync::Arc;

use mrv_mailbox::PrepareContext;
use mrv_store::Store;
use mrv_types::{AccountId, AdaptiveSize, FolderFlags, FolderId};

use crate::folder_sync::{FolderSyncStats, LocalFolder, SyncContext, SyncFolder, sync_folder};
use crate::prefetch::folder_rank;
use crate::{MailBackend, SyncError, SyncEvents, refresh_folders};

/// What one pass did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountSyncReport {
    /// Folders synced without error, with what each did.
    pub folders: Vec<(FolderId, FolderSyncStats)>,
    /// Folders whose sync failed, with the error text; the pass went on.
    pub failed: Vec<(FolderId, String)>,
}

/// The pieces a pass needs, besides the server.
pub struct SyncPass<'a> {
    pub store: &'a Arc<Store>,
    pub account: AccountId,
    pub events: &'a dyn SyncEvents,
    pub sizes: &'a mut AdaptiveSize,
    /// Says which folder is being synced, for the status.
    pub current: &'a (dyn Fn(Option<&str>) + Sync),
}

// ANCHOR: sync_account
/// Refreshes the folder list, then syncs each synced folder in order. A
/// folder that fails is recorded and skipped unless the error is the
/// connection itself, which ends the pass as offline. Emits
/// `account_synced` at the end.
///
/// # Errors
///
/// [`SyncError::Backend`] when the server can't be reached, store errors
/// as they happen.
pub async fn sync_account(
    backend: &dyn MailBackend,
    pass: &mut SyncPass<'_>,
) -> Result<AccountSyncReport, SyncError> {
    refresh_folders(backend, pass.store, pass.account, pass.events).await?;
    let folders = synced_folders(pass.store, pass.account).await?;
    let report = sync_folders(backend, pass, folders).await?;
    pass.events.account_synced(pass.account);
    Ok(report)
}
// ANCHOR_END: sync_account

/// Syncs `folders` in order. A folder that fails is recorded and skipped,
/// unless the connection itself is lost, which ends the pass.
///
/// # Errors
///
/// As [`sync_account`].
pub(crate) async fn sync_folders(
    backend: &dyn MailBackend,
    pass: &mut SyncPass<'_>,
    folders: Vec<SyncFolder>,
) -> Result<AccountSyncReport, SyncError> {
    let prepare = PrepareContext {
        localized_re: Vec::new(),
        received_at: mrv_mailbox::unix_now(),
    };
    let mut report = AccountSyncReport::default();
    for folder in folders {
        (pass.current)(Some(&folder.path));
        let mut cx = SyncContext {
            events: pass.events,
            prepare: &prepare,
            sizes: pass.sizes,
        };
        match sync_folder(backend, pass.store, &folder, &mut cx).await {
            Ok(stats) => report.folders.push((folder.id, stats)),
            Err(error) if is_connection_lost(&error) => {
                (pass.current)(None);
                return Err(error);
            }
            Err(error) => report.failed.push((folder.id, error.to_string())),
        }
    }
    (pass.current)(None);
    Ok(report)
}

// ANCHOR: sync_one
/// One folder brought up to date outside a pass, as the IDLE loop asks
/// after the server reported a change.
///
/// # Errors
///
/// As [`sync_folder`].
pub async fn sync_one(
    backend: &dyn MailBackend,
    pass: &mut SyncPass<'_>,
    folder: &SyncFolder,
) -> Result<FolderSyncStats, SyncError> {
    let prepare = PrepareContext {
        localized_re: Vec::new(),
        received_at: mrv_mailbox::unix_now(),
    };
    let mut cx = SyncContext {
        events: pass.events,
        prepare: &prepare,
        sizes: pass.sizes,
    };
    (pass.current)(Some(&folder.path));
    let result = sync_folder(backend, pass.store, folder, &mut cx).await;
    (pass.current)(None);
    result
}
// ANCHOR_END: sync_one

/// The account's selectable server folders: Inbox, Drafts, Sent, the rest,
/// Junk, Trash.
pub(crate) async fn synced_folders(
    store: &Arc<Store>,
    account: AccountId,
) -> Result<Vec<SyncFolder>, SyncError> {
    let mut folders = store
        .readers()
        .read(move |conn| LocalFolder::load_all(conn, account))
        .await?;
    folders.retain(|f| f.remote_path.is_some() && !f.flags.contains(FolderFlags::IMAP_NOSELECT));
    folders.sort_by_key(|f| (folder_rank(f.flags), f.id));
    Ok(folders
        .into_iter()
        .filter_map(|f| {
            Some(SyncFolder {
                id: f.id,
                account,
                path: f.remote_path?,
            })
        })
        .collect())
}

/// A lost connection or a refused login ends the pass; a `NO` for one
/// folder doesn't.
fn is_connection_lost(error: &SyncError) -> bool {
    use crate::BackendError;
    use mrv_imap::ImapError;
    matches!(
        error,
        SyncError::Backend(BackendError::Imap(
            ImapError::Network(_)
                | ImapError::Tls(_)
                | ImapError::Bye
                | ImapError::Timeout
                | ImapError::Auth
        ))
    )
}
