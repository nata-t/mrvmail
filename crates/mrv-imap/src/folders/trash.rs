//! Creating Trash when an account has none (decision 0090), as
//! `MailboxDiscoveryFinished` does under the move-to-Trash delete model.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use mrv_types::{FolderFlags, RemoteFolder};

use super::NamespaceList;
use super::special_names::trash_path;
use crate::{ImapConnection, ImapError};

impl ImapConnection {
    // ANCHOR: ensure_trash
    /// Creates and subscribes `Trash` when no folder has the Trash role and
    /// deleting moves messages there. A refused CREATE is logged and
    /// discovery goes on without Trash.
    ///
    /// # Errors
    ///
    /// Only when the connection breaks.
    pub async fn ensure_trash(
        &mut self,
        folders: &mut Vec<RemoteFolder>,
        namespaces: &NamespaceList,
        moves_to_trash: bool,
    ) -> Result<(), ImapError> {
        if !moves_to_trash || folders.iter().any(|f| f.flags.contains(FolderFlags::TRASH)) {
            return Ok(());
        }
        let (path, parent_path, delimiter) = trash_path(namespaces);
        let mailbox =
            Mailbox::try_from(path.clone()).map_err(|_| ImapError::protocol("bad Trash name"))?;
        match self
            .execute_ok(CommandBody::Create {
                mailbox: mailbox.clone(),
            })
            .await
        {
            Ok(_) => {}
            Err(ImapError::No { text } | ImapError::Bad { text }) => {
                tracing::warn!(%path, %text, "couldn't create Trash");
                return Ok(());
            }
            Err(error) => return Err(error),
        }
        let subscribed = self
            .execute_ok(CommandBody::Subscribe { mailbox })
            .await
            .is_ok();
        let flags = FolderFlags::MAIL
            | FolderFlags::IMAP_BOX
            | FolderFlags::IMAP_PERSONAL
            | FolderFlags::TRASH;
        folders.push(RemoteFolder {
            remote_path: path,
            name: "Trash".into(),
            parent_path,
            delimiter,
            flags,
            subscribed,
        });
        Ok(())
    }
    // ANCHOR_END: ensure_trash
}
