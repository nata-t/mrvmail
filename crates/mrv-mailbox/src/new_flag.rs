//! Clearing `New` when the user opens a folder (10.4.2), as Thunderbird
//! clears `nsMsgMessageFlags::New` once a folder has been looked at.
use mrv_types::{FolderId, MessageFlags, MessageId};
use rusqlite::params;

use crate::{MailboxError, MailboxService};

impl MailboxService {
    // ANCHOR: clear_new
    /// Clears `New` on every message in `folder` and returns them; open
    /// views hear `messages_changed`.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be written.
    pub async fn clear_new(&self, folder: FolderId) -> Result<Vec<MessageId>, MailboxError> {
        let new = MessageFlags::NEW.bits();
        let cleared = self
            .writer()
            .write(move |tx| {
                let mut ids = tx.prepare_cached(
                    "SELECT m.id FROM messages m JOIN message_locations l ON l.message_id = m.id \
                     WHERE l.folder_id = ?1 AND (m.flags & ?2) != 0",
                )?;
                let ids: Vec<MessageId> = ids
                    .query_map(params![folder.0, new], |row| row.get(0).map(MessageId))?
                    .collect::<Result<_, _>>()?;
                let mut clear =
                    tx.prepare_cached("UPDATE messages SET flags = flags & ~?2 WHERE id = ?1")?;
                for id in &ids {
                    clear.execute(params![id.0, new])?;
                }
                Ok(ids)
            })
            .await?;
        if !cleared.is_empty() {
            self.events().messages_changed(&cleared);
        }
        Ok(cleared)
    }
    // ANCHOR_END: clear_new
}
