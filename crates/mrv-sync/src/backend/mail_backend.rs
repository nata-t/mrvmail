//! What every mail server looks like to the sync engine. IMAP implements it
//! now; POP3 (Phase 20) and Exchange (Phase 21) later. The message methods
//! default to [`BackendError::Unsupported`], so a backend adds them one at
//! a time and the sync planner falls back where a server has less.
use std::time::Duration;

use super::{FolderStatus, PushOutcome};
use crate::BackendError;
use futures_util::stream::BoxStream;
use mrv_imap::Preview;
use mrv_types::{
    DecodedPart, FetchedHeader, FlagUpdate, RemoteFolder, SelectInfo, SelectMode, UidSet,
};

/// Headers as they arrive, batch by batch, so a 50k-message folder shows
/// rows before the fetch ends.
pub type HeaderStream<'a> = BoxStream<'a, Result<FetchedHeader, BackendError>>;

// ANCHOR: mail_backend
/// A mail server as the sync engine sees it: folders now, messages from
/// Phase 9. Implementations own their connections and never touch the
/// store.
#[async_trait::async_trait]
pub trait MailBackend: Send + Sync {
    /// Every folder on the server, with its parent, flags and subscription.
    /// A partial list is never returned: a failed listing is an error, so a
    /// cut-off discovery can't delete folders (`test_imapOutOfStepResponse.js`).
    ///
    /// # Errors
    ///
    /// When the server can't be reached, refuses the login, or the listing
    /// breaks off.
    async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError>;

    /// The message counts of one selectable folder.
    ///
    /// # Errors
    ///
    /// [`BackendError::NoSuchFolder`] when the server has no such folder or
    /// won't give its status; connection errors as they happen.
    async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError>;

    /// The counts of several folders, by path. A folder the server won't
    /// report is left out; the others still come back
    /// (`test_dontStatNoSelect.js`). Backends with a bulk command (IMAP
    /// LIST-STATUS) answer in one round trip.
    ///
    /// # Errors
    ///
    /// Connection errors only.
    async fn folder_statuses(
        &self,
        paths: &[String],
    ) -> Result<Vec<(String, FolderStatus)>, BackendError> {
        let mut statuses = Vec::with_capacity(paths.len());
        for path in paths {
            match self.folder_status(path).await {
                Ok(status) => statuses.push((path.clone(), status)),
                Err(BackendError::NoSuchFolder(_)) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(statuses)
    }

    /// What the server announced, for the strategy planner. A backend
    /// without IMAP extensions answers nothing, which means the plain path.
    ///
    /// # Errors
    ///
    /// Connection errors as they happen.
    async fn capabilities(&self) -> Result<mrv_imap::Capabilities, BackendError> {
        Ok(mrv_imap::Capabilities::default())
    }

    // ANCHOR: message_methods
    /// Opens a folder and reports where it stands (9.3.1, 9.4.2, 9.5.1).
    ///
    /// # Errors
    ///
    /// [`BackendError::NoSuchFolder`] when the folder is gone; connection
    /// errors as they happen.
    async fn select(&self, path: &str, mode: SelectMode) -> Result<SelectInfo, BackendError> {
        let _ = (path, mode);
        Err(BackendError::Unsupported("select"))
    }

    /// Streams the headers of `uids` in the folder, in no promised order
    /// (9.2.1). The caller picks the batches and their order.
    ///
    /// # Errors
    ///
    /// Connection errors when the fetch can't start; later ones come
    /// through the stream.
    async fn fetch_headers(
        &self,
        path: &str,
        uids: &UidSet,
    ) -> Result<HeaderStream<'_>, BackendError> {
        let _ = (path, uids);
        Err(BackendError::Unsupported("fetch_headers"))
    }

    /// The current flags of `uids`, or with `changed_since`, only those
    /// changed after that MODSEQ (9.4.1).
    ///
    /// # Errors
    ///
    /// [`BackendError::Unsupported`] when `changed_since` is given and the
    /// server has no CONDSTORE; connection errors as they happen.
    async fn fetch_flags(
        &self,
        path: &str,
        uids: &UidSet,
        changed_since: Option<u64>,
    ) -> Result<Vec<FlagUpdate>, BackendError> {
        let _ = (path, uids, changed_since);
        Err(BackendError::Unsupported("fetch_flags"))
    }

    /// Every UID in the folder (`UID SEARCH ALL`), for the initial sync and
    /// for finding expunges without QRESYNC (9.2.5, 9.4.2, 9.5.1).
    ///
    /// # Errors
    ///
    /// Connection errors as they happen.
    async fn search_all_uids(&self, path: &str) -> Result<UidSet, BackendError> {
        let _ = path;
        Err(BackendError::Unsupported("search_all_uids"))
    }

    /// The first `bytes` of each message's body with its content headers,
    /// for list snippets before the body is downloaded (9.2.6).
    ///
    /// # Errors
    ///
    /// Connection errors as they happen.
    async fn fetch_previews(
        &self,
        path: &str,
        uids: &UidSet,
        bytes: u32,
    ) -> Result<Vec<Preview>, BackendError> {
        let _ = (path, uids, bytes);
        Err(BackendError::Unsupported("fetch_previews"))
    }

    /// The raw message, whole or, with `limit`, its first bytes (9.7.1).
    ///
    /// # Errors
    ///
    /// [`BackendError::Protocol`] when the message is gone or the download
    /// broke off; connection errors as they happen.
    async fn fetch_message(
        &self,
        path: &str,
        uid: u32,
        limit: Option<u64>,
    ) -> Result<Vec<u8>, BackendError> {
        let _ = (path, uid, limit);
        Err(BackendError::Unsupported("fetch_message"))
    }

    /// One MIME part, transfer-decoded (9.7.2).
    ///
    /// # Errors
    ///
    /// As [`MailBackend::fetch_message`].
    async fn fetch_part(
        &self,
        path: &str,
        uid: u32,
        part: &str,
    ) -> Result<DecodedPart, BackendError> {
        let _ = (path, uid, part);
        Err(BackendError::Unsupported("fetch_part"))
    }
    // ANCHOR_END: message_methods

    /// Waits up to `max_wait` for the server to report a change in the
    /// folder (10.1.1). Backends without push keep this default, so the
    /// account falls back to polling.
    ///
    /// # Errors
    ///
    /// Connection errors as they happen.
    async fn wait_for_changes(
        &self,
        path: &str,
        max_wait: Duration,
    ) -> Result<PushOutcome, BackendError> {
        let _ = (path, max_wait);
        Ok(PushOutcome::Unsupported)
    }

    /// Drops every connection that may be dead without knowing it, so the
    /// next command opens fresh ones (after a wake from sleep, 10.3.4).
    fn reconnect(&self) {}

    /// Whether push also reports the other folders now (IMAP NOTIFY,
    /// 10.2.5), so their poll can wait longer.
    fn push_covers_other_folders(&self) -> bool {
        false
    }
}
// ANCHOR_END: mail_backend

#[cfg(test)]
#[path = "mail_backend_tests.rs"]
mod tests;
