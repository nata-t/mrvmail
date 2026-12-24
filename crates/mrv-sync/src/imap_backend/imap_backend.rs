//! [`MailBackend`] over an [`ImapPool`]: the folder discovery of
//! `nsImapProtocol::DiscoverMailboxList` and the per-folder `STATUS` of
//! `nsImapMailFolder::UpdateStatus`, on pooled connections.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::Data;
use imap_next::imap_types::status::{StatusDataItem, StatusDataItemName};
use mrv_imap::{
    CapabilityFlags, ImapError, ImapPool, ListPlan, NamespaceList, PooledConn, Purpose,
    RoleChoices, assign_special_roles, build_folder_tree,
};
use mrv_types::RemoteFolder;

use super::SessionFacts;
use crate::{BackendError, FolderStatus, MailBackend};

/// How roles are filled in after a listing (`special_names.rs`).
#[derive(Debug, Clone, Default)]
pub struct FolderRules {
    /// Folders the identity's copies settings chose, by role.
    pub choices: RoleChoices,
    /// Deleting moves to Trash, so a missing Trash is created (decision 0090).
    pub moves_to_trash: bool,
}

/// One account's IMAP server as a [`MailBackend`].
pub struct ImapBackend {
    pool: ImapPool,
    facts: SessionFacts,
    rules: FolderRules,
}

const STATUS_ITEMS: [StatusDataItemName; 4] = [
    StatusDataItemName::Messages,
    StatusDataItemName::Unseen,
    StatusDataItemName::UidNext,
    StatusDataItemName::UidValidity,
];

/// The same items for `LIST … RETURN (STATUS (…))` (RFC 5819).
const LIST_STATUS: &str = r#"LIST "" "*" RETURN (STATUS (MESSAGES UNSEEN UIDNEXT UIDVALIDITY))"#;

impl ImapBackend {
    #[must_use]
    pub fn new(pool: ImapPool, facts: SessionFacts, rules: FolderRules) -> Self {
        Self { pool, facts, rules }
    }

    /// The listing plan: what the session setup recorded, or one personal
    /// namespace with the delimiter `LIST "" ""` reports.
    async fn plan(&self, conn: &mut PooledConn) -> Result<ListPlan, ImapError> {
        if let Some(plan) = self.facts.plan() {
            return Ok(plan);
        }
        let delimiter = conn.hierarchy_delimiter().await?;
        Ok(ListPlan {
            namespaces: NamespaceList::single_personal(delimiter),
            server_id: None,
        })
    }
}

#[async_trait::async_trait]
impl MailBackend for ImapBackend {
    // ANCHOR: imap_list_folders
    /// LIST and LSUB per namespace, the tree with its missing parents, the
    /// roles by attribute and name, then a Trash if none exists.
    async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError> {
        let mut conn = self.pool.checkout(Purpose::AnyAuthenticated).await?;
        let plan = self.plan(&mut conn).await?;
        let mailboxes = conn.list_mailboxes(&plan).await?;
        let mut folders = build_folder_tree(mailboxes, &plan.namespaces);
        assign_special_roles(&mut folders, &plan.namespaces, &self.rules.choices);
        conn.ensure_trash(&mut folders, &plan.namespaces, self.rules.moves_to_trash)
            .await?;
        Ok(folders)
    }
    // ANCHOR_END: imap_list_folders

    async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError> {
        let mailbox = Mailbox::try_from(path.to_owned())
            .map_err(|_| BackendError::NoSuchFolder(path.to_owned()))?;
        let command = CommandBody::Status {
            mailbox,
            item_names: STATUS_ITEMS.as_slice().into(),
        };
        let mut conn = self.pool.checkout(Purpose::AnyAuthenticated).await?;
        let completed = match conn.execute_ok(command).await {
            Ok(completed) => completed,
            Err(ImapError::No { .. } | ImapError::Bad { .. }) => {
                return Err(BackendError::NoSuchFolder(path.to_owned()));
            }
            Err(error) => return Err(error.into()),
        };
        completed
            .data
            .iter()
            .find_map(|data| match data {
                Data::Status { items, .. } => Some(status_from_items(items)),
                _ => None,
            })
            .ok_or_else(|| BackendError::Protocol(format!("STATUS {path} without a reply")))
    }

    // ANCHOR: folder_statuses
    /// One `LIST … RETURN (STATUS …)` when the server has LIST-STATUS, else
    /// a `STATUS` per folder. Either way `\Noselect` folders get no status.
    async fn folder_statuses(
        &self,
        paths: &[String],
    ) -> Result<Vec<(String, FolderStatus)>, BackendError> {
        let mut conn = self.pool.checkout(Purpose::AnyAuthenticated).await?;
        if !conn.capabilities().has(CapabilityFlags::LIST_STATUS) {
            drop(conn);
            return one_by_one(self, paths).await;
        }
        let completed = conn.execute_raw(LIST_STATUS).await?;
        let mut statuses = Vec::new();
        for data in &completed.data {
            let Data::Status { mailbox, items } = data else {
                continue;
            };
            let name = mailbox_text(mailbox);
            if let Some(path) = paths.iter().find(|path| path.as_str() == name) {
                statuses.push((path.clone(), status_from_items(items)));
            }
        }
        Ok(statuses)
    }
    // ANCHOR_END: folder_statuses
}

/// `STATUS` for each path, skipping folders the server won't report.
async fn one_by_one(
    backend: &ImapBackend,
    paths: &[String],
) -> Result<Vec<(String, FolderStatus)>, BackendError> {
    let mut statuses = Vec::with_capacity(paths.len());
    for path in paths {
        match backend.folder_status(path).await {
            Ok(status) => statuses.push((path.clone(), status)),
            Err(BackendError::NoSuchFolder(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(statuses)
}

/// The mailbox as sent, INBOX in its canonical case.
fn mailbox_text(mailbox: &Mailbox<'_>) -> String {
    match mailbox {
        Mailbox::Inbox => "INBOX".to_owned(),
        Mailbox::Other(other) => String::from_utf8_lossy(other.as_ref()).into_owned(),
    }
}

/// The items of a `* STATUS` line; unknown ones are ignored.
pub(crate) fn status_from_items(items: &[StatusDataItem]) -> FolderStatus {
    let mut status = FolderStatus::default();
    for item in items {
        match item {
            StatusDataItem::Messages(n) => status.messages = *n,
            StatusDataItem::Unseen(n) => status.unseen = *n,
            StatusDataItem::UidNext(n) => status.uid_next = Some(n.get()),
            StatusDataItem::UidValidity(n) => status.uid_validity = Some(n.get()),
            _ => {}
        }
    }
    status
}
