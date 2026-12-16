use mail_parser::MessageParser;
use mrv_mime::{PartId, build_part_tree, decoded_part};
use mrv_store::BlobHash;
use mrv_types::MessageId;
use rusqlite::OptionalExtension;

use crate::{MailboxError, MailboxService};

/// One MIME part's decoded bytes and its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartBytes {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

impl MailboxService {
    /// The raw bytes of a stored message; `None` when there is no such
    /// message or its body isn't stored.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database or blob can't be read.
    pub async fn message_raw(&self, id: MessageId) -> Result<Option<Vec<u8>>, MailboxError> {
        let hash: Option<String> = self
            .readers()
            .read(move |conn| {
                Ok(conn
                    .query_row(
                        "SELECT blob_hash FROM messages WHERE id = ?1",
                        [id.0],
                        |r| r.get(0),
                    )
                    .optional()?
                    .flatten())
            })
            .await?;
        let Some(hash) = hash.and_then(|h| h.parse::<BlobHash>().ok()) else {
            return Ok(None);
        };
        Ok(Some(self.blobs().get(&hash)?))
    }

    // ANCHOR: message_part
    /// One part of a stored message, decoded, with its type from the part
    /// tree; `None` when the message or the part doesn't exist.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database or blob can't be read.
    pub async fn message_part(
        &self,
        id: MessageId,
        part: &PartId,
    ) -> Result<Option<PartBytes>, MailboxError> {
        let Some(raw) = self.message_raw(id).await? else {
            return Ok(None);
        };
        let Some(message) = MessageParser::new().parse(&raw) else {
            return Ok(None);
        };
        let tree = build_part_tree(&message);
        let Some(node) = tree.find(part) else {
            return Ok(None);
        };
        Ok(decoded_part(&message, part).map(|bytes| PartBytes {
            content_type: node.content_type.clone(),
            bytes,
        }))
    }
    // ANCHOR_END: message_part
}
