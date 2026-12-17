use mrv_store::{RemoteAction, list_permissions, remove_permission};
use mrv_types::{MessageDetail, MessageId, RemotePermissionView, RemoteScope};

use mrv_mailbox::unix_now;

use crate::{Core, CoreError, CoreEvent};

impl Core {
    /// One message's detail for the reader, with this run's "Show once"
    /// choice applied to its remote-content summary.
    ///
    /// # Errors
    ///
    /// [`CoreError::Mailbox`] if there is no such message or it can't be read.
    pub async fn message_detail(&self, id: MessageId) -> Result<MessageDetail, CoreError> {
        Ok(self.mailbox.message_detail(id, self.shown_once(id)).await?)
    }

    // ANCHOR: allow_remote_content
    /// Lets message `id` load remote content: once (this run only), or
    /// always for its sender's address or domain. The open frames reload on
    /// `CoreEvent::RemoteContentChanged`: this message for `Once`; every
    /// message (an empty list) for a sender or domain.
    ///
    /// # Errors
    ///
    /// [`CoreError::Mailbox`] if the message has no usable sender, or the
    /// store can't be written.
    pub async fn allow_remote_content(
        &self,
        id: MessageId,
        scope: RemoteScope,
    ) -> Result<(), CoreError> {
        let message_ids = match scope {
            RemoteScope::Once => {
                if let Ok(mut once) = self.shown_once.lock() {
                    once.insert(id);
                }
                vec![id]
            }
            RemoteScope::Sender | RemoteScope::Domain => {
                let whole_domain = scope == RemoteScope::Domain;
                self.mailbox
                    .allow_sender(id, whole_domain, unix_now())
                    .await?;
                Vec::new()
            }
        };
        self.events
            .emit(CoreEvent::RemoteContentChanged { message_ids });
        Ok(())
    }
    // ANCHOR_END: allow_remote_content

    /// Every stored sender and domain permission, by pattern.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if they can't be read.
    pub async fn list_remote_permissions(&self) -> Result<Vec<RemotePermissionView>, CoreError> {
        let stored = self.store.readers().read(list_permissions).await?;
        Ok(stored
            .into_iter()
            .map(|p| RemotePermissionView {
                pattern: p.pattern,
                allowed: p.action == RemoteAction::Allow,
                created_at: p.created_at.saturating_mul(1000),
            })
            .collect())
    }

    /// Forgets a permission; open bodies reload. Returns whether there was one.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if it can't be removed.
    pub async fn remove_remote_permission(&self, pattern: String) -> Result<bool, CoreError> {
        let removed = self
            .store
            .writer()
            .write(move |tx| remove_permission(tx, &pattern))
            .await?;
        if removed {
            self.events.emit(CoreEvent::RemoteContentChanged {
                message_ids: Vec::new(),
            });
        }
        Ok(removed)
    }
}
