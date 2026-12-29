//! [`MailBackend`] over an [`ImapPool`]: the folder discovery of
//! `nsImapProtocol::DiscoverMailboxList` and the per-folder `STATUS` of
//! `nsImapMailFolder::UpdateStatus`, on pooled connections.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::Data;
use imap_next::imap_types::status::StatusDataItemName;
use mrv_imap::{
    CapabilityFlags, ImapError, ImapPool, ListPlan, NamespaceList, PooledConn, Preview, Purpose,
    RoleChoices, assign_special_roles, build_folder_tree,
};
use mrv_types::{
    DecodedPart, FetchedHeader, FlagUpdate, RemoteFolder, SelectInfo, SelectMode, UidSet,
};

use super::SessionFacts;
use super::messages;
use super::status::{mailbox_text, one_by_one, status_from_items};
use crate::{BackendError, FolderStatus, HeaderStream, MailBackend};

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
    pub(crate) pool: ImapPool,
    facts: SessionFacts,
    rules: FolderRules,
    /// The body chunk size, learned across messages (`AdjustChunkSize`).
    pub(crate) body_sizes: std::sync::Mutex<mrv_types::AdaptiveSize>,
    /// The connection kept for IDLE (10.1).
    pub(crate) idle: super::push::IdleSlot,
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
        Self {
            pool,
            facts,
            rules,
            body_sizes: std::sync::Mutex::new(mrv_types::AdaptiveSize::bytes()),
            idle: super::push::IdleSlot::default(),
        }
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

    async fn capabilities(&self) -> Result<mrv_imap::Capabilities, BackendError> {
        let conn = self.pool.checkout(Purpose::AnyAuthenticated).await?;
        Ok(conn.capabilities().clone())
    }

    async fn select(&self, path: &str, mode: SelectMode) -> Result<SelectInfo, BackendError> {
        messages::select(self, path, &mode).await
    }

    async fn fetch_headers(
        &self,
        path: &str,
        uids: &UidSet,
    ) -> Result<HeaderStream<'_>, BackendError> {
        let headers: Vec<FetchedHeader> = messages::fetch_headers(self, path, uids).await?;
        Ok(Box::pin(futures_util::stream::iter(
            headers.into_iter().map(Ok),
        )))
    }

    async fn search_all_uids(&self, path: &str) -> Result<UidSet, BackendError> {
        messages::search_all_uids(self, path).await
    }

    async fn fetch_flags(
        &self,
        path: &str,
        uids: &UidSet,
        changed_since: Option<u64>,
    ) -> Result<Vec<FlagUpdate>, BackendError> {
        messages::fetch_flags(self, path, uids, changed_since).await
    }

    async fn fetch_previews(
        &self,
        path: &str,
        uids: &UidSet,
        bytes: u32,
    ) -> Result<Vec<Preview>, BackendError> {
        messages::fetch_previews(self, path, uids, bytes).await
    }

    async fn fetch_message(
        &self,
        path: &str,
        uid: u32,
        limit: Option<u64>,
    ) -> Result<Vec<u8>, BackendError> {
        messages::fetch_message(self, path, uid, limit).await
    }

    async fn fetch_part(
        &self,
        path: &str,
        uid: u32,
        part: &str,
    ) -> Result<DecodedPart, BackendError> {
        let mut conn = messages::selected(self, path).await?;
        Ok(mrv_imap::fetch_part(&mut conn, uid, part).await?)
    }

    async fn wait_for_changes(
        &self,
        path: &str,
        max_wait: std::time::Duration,
    ) -> Result<crate::PushOutcome, BackendError> {
        super::push::wait_for_changes(self, path, max_wait).await
    }
}
