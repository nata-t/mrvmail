use mrv_types::{RemoteFolder, UidSet};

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
                highest_modseq: None,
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

#[tokio::test]
async fn message_methods_default_to_unsupported() {
    let backend = FixedBackend(vec![]);
    let select = backend
        .select("INBOX", SelectMode::Plain)
        .await
        .unwrap_err();
    assert!(matches!(select, BackendError::Unsupported("select")));
    let uids = UidSet::single(1);
    assert!(backend.fetch_headers("INBOX", &uids).await.is_err());
    assert!(backend.fetch_flags("INBOX", &uids, None).await.is_err());
    assert!(backend.search_all_uids("INBOX").await.is_err());
    assert!(backend.fetch_message("INBOX", 1, None).await.is_err());
    let part = backend.fetch_part("INBOX", 1, "1").await.unwrap_err();
    assert_eq!(part.to_string(), "the server can't fetch_part");
    assert!(!part.is_auth());
}

#[tokio::test]
async fn push_defaults_to_unsupported() {
    let backend = FixedBackend(vec![]);
    let outcome = backend
        .wait_for_changes("INBOX", std::time::Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(outcome, PushOutcome::Unsupported);
}
