use mail_parser::MessageParser;
use mrv_mime::{PartId, decoded_part};
use mrv_store::{StoredAttachment, attachment_by_id, attachments_of};
use mrv_types::MessageId;

use super::unique_file_names;
use crate::{MailboxError, MailboxService};

/// One attachment's decoded bytes, ready to open or save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentContent {
    pub id: i64,
    pub message_id: MessageId,
    /// A safe file name, unique among the attachments decoded with it.
    pub file_name: String,
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// The decoded bytes of part `part` of the raw message; `None` when the
/// message doesn't parse or has no such part.
#[must_use]
pub fn decode_attachment(raw: &[u8], part: &PartId) -> Option<Vec<u8>> {
    let message = MessageParser::new().parse(raw)?;
    decoded_part(&message, part)
}

/// The name an attachment is shown and saved under: its file name, or
/// `part-<id>` when it has none.
#[must_use]
pub fn display_name(attachment: &StoredAttachment) -> String {
    attachment
        .fields
        .filename
        .clone()
        .unwrap_or_else(|| format!("part-{}", attachment.fields.part_id))
}

impl MailboxService {
    // ANCHOR: attachment_content
    /// One attachment, decoded, named uniquely among its message's
    /// attachments; `None` if there is no such attachment or its part is
    /// gone. An empty attachment comes back with no bytes.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database or blob can't be read.
    pub async fn attachment_content(
        &self,
        id: i64,
    ) -> Result<Option<AttachmentContent>, MailboxError> {
        let row = self
            .readers()
            .read(move |conn| attachment_by_id(conn, id))
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let all = self.attachment_contents(row.message_id, false).await?;
        Ok(all.into_iter().find(|a| a.id == id))
    }
    // ANCHOR_END: attachment_content

    /// A message's attachments, decoded and uniquely named, in part order;
    /// `listed_only` leaves out inline parts the body shows (Save all).
    /// Parts that can't be found are skipped.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database or blob can't be read.
    pub async fn attachment_contents(
        &self,
        message: MessageId,
        listed_only: bool,
    ) -> Result<Vec<AttachmentContent>, MailboxError> {
        let rows = self
            .readers()
            .read(move |conn| attachments_of(conn, message))
            .await?;
        let rows: Vec<StoredAttachment> = rows
            .into_iter()
            .filter(|a| !(listed_only && a.fields.is_inline))
            .collect();
        let Some(raw) = self.message_raw(message).await? else {
            return Ok(Vec::new());
        };
        let Some(parsed) = MessageParser::new().parse(&raw) else {
            return Ok(Vec::new());
        };
        let names = unique_file_names(&rows.iter().map(display_name).collect::<Vec<_>>());
        Ok(rows
            .into_iter()
            .zip(names)
            .filter_map(|(row, file_name)| {
                let part = PartId::parse(&row.fields.part_id)?;
                Some(AttachmentContent {
                    id: row.id,
                    message_id: message,
                    file_name,
                    content_type: row.fields.mime_type,
                    bytes: decoded_part(&parsed, &part)?,
                })
            })
            .collect())
    }
}
