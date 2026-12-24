//! Message and unread counts for the sidebar, from `STATUS` (or LIST-STATUS)
//! on every selectable folder, as `nsImapIncomingServer::PerformBiff` and
//! `nsImapMailFolder::UpdateStatus` do. Phase 9 recomputes them from local
//! rows after each sync; until then these are what the server says.
use mrv_store::{StoreError, set_folder_counts};
use mrv_types::{FolderFlags, FolderId};
use rusqlite::Connection;

use super::LocalFolder;
use crate::{BackendError, FolderStatus, MailBackend};

/// The folders whose counts a server can report: on the server, and not
/// `\Noselect` (`test_dontStatNoSelect.js`).
fn countable(folders: &[LocalFolder]) -> impl Iterator<Item = (&LocalFolder, &str)> {
    folders
        .iter()
        .filter(|folder| !folder.flags.contains(FolderFlags::IMAP_NOSELECT))
        .filter_map(|folder| Some((folder, folder.remote_path.as_deref()?)))
}

// ANCHOR: fetch_counts
/// The server's counts for every selectable folder, paired with the row
/// they belong to. A folder the server won't report is left out.
///
/// # Errors
///
/// When the connection fails.
pub async fn fetch_counts(
    backend: &dyn MailBackend,
    folders: &[LocalFolder],
) -> Result<Vec<(FolderId, FolderStatus)>, BackendError> {
    let paths: Vec<String> = countable(folders)
        .map(|(_, path)| path.to_owned())
        .collect();
    let statuses = backend.folder_statuses(&paths).await?;
    Ok(statuses
        .into_iter()
        .filter_map(|(path, status)| {
            let (folder, _) = countable(folders).find(|(_, known)| *known == path)?;
            Some((folder.id, status))
        })
        .collect())
}
// ANCHOR_END: fetch_counts

/// Writes the counts that differ from the stored ones and returns the
/// folders that changed.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if an update fails.
pub fn write_counts(
    conn: &Connection,
    folders: &[LocalFolder],
    counts: &[(FolderId, FolderStatus)],
) -> Result<Vec<FolderId>, StoreError> {
    let mut changed = Vec::new();
    for (id, status) in counts {
        let stored = folders.iter().find(|folder| folder.id == *id);
        let same = stored.is_some_and(|folder| {
            folder.total_count == status.messages && folder.unread_count == status.unseen
        });
        if same {
            continue;
        }
        set_folder_counts(conn, *id, status.messages, status.unseen)?;
        changed.push(*id);
    }
    Ok(changed)
}

#[cfg(test)]
#[path = "counts_tests.rs"]
mod tests;
