//! What every mail server looks like to the sync engine. IMAP implements it
//! now; POP3 (Phase 20) and Exchange (Phase 21) later. Phase 9 adds the
//! message methods.
use mrv_types::RemoteFolder;

use crate::BackendError;

/// What `STATUS` tells about one folder (RFC 3501 §6.3.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FolderStatus {
    pub messages: u32,
    pub unseen: u32,
    /// `None` when the server left it out (`OmitUidNext`, 8.7.3).
    pub uid_next: Option<u32>,
    pub uid_validity: Option<u32>,
}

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
}
// ANCHOR_END: mail_backend

#[cfg(test)]
mod tests {
    use super::*;

    /// A backend over fixed lists, for the sync tests that need no server.
    struct FixedBackend(Vec<RemoteFolder>);

    #[async_trait::async_trait]
    impl MailBackend for FixedBackend {
        async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError> {
            Ok(self.0.clone())
        }

        async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError> {
            if self.0.iter().any(|f| f.remote_path == path) {
                return Ok(FolderStatus {
                    messages: 3,
                    unseen: 1,
                    uid_next: Some(4),
                    uid_validity: Some(1),
                });
            }
            Err(BackendError::NoSuchFolder(path.to_owned()))
        }
    }

    #[tokio::test]
    async fn a_backend_is_usable_through_the_trait_object() {
        let inbox = RemoteFolder {
            remote_path: "INBOX".into(),
            name: "INBOX".into(),
            parent_path: None,
            delimiter: Some('/'),
            flags: mrv_types::FolderFlags::INBOX,
            subscribed: true,
        };
        let backend: Box<dyn MailBackend> = Box::new(FixedBackend(vec![inbox]));
        assert_eq!(backend.list_folders().await.unwrap().len(), 1);
        assert_eq!(backend.folder_status("INBOX").await.unwrap().unseen, 1);
        let missing = backend.folder_status("Nope").await.unwrap_err();
        assert!(matches!(missing, BackendError::NoSuchFolder(_)));
        assert!(!missing.is_auth());
        let paths = ["Nope".to_owned(), "INBOX".to_owned()];
        let statuses = backend.folder_statuses(&paths).await.unwrap();
        assert_eq!(statuses.len(), 1, "the missing folder is skipped");
        assert_eq!(statuses[0].0, "INBOX");
    }
}
