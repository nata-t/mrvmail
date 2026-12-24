//! One account's folders as rows, for the sidebar's tree (8.8.1).
use mrv_store::{RemoteFolderRow, list_remote_folders};
use mrv_types::AccountId;

use crate::{Core, CoreError};

impl Core {
    /// Every folder of `account` with its server-side columns (path,
    /// subscription, flags, counts, sort order), in row order. The webview
    /// nests and sorts them.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the database can't be read.
    pub async fn folder_rows(&self, account: AccountId) -> Result<Vec<RemoteFolderRow>, CoreError> {
        Ok(self
            .store
            .readers()
            .read(move |conn| list_remote_folders(conn, account))
            .await?)
    }
}
