use super::stored_header::stored_header;
use mail_parser::MessageParser;
use mrv_mime::{BodyChoice, PartNode, build_part_tree, select_body};
use mrv_store::{BlobHash, StoredAttachment, attachments_of};
use mrv_types::HeaderView;
use mrv_types::{
    AttachmentView, BodyAvailability, BodyInfo, BodyKind, MessageDetail, MessageId, MessageInfo,
    PartOutline,
};
use rusqlite::OptionalExtension;

use super::{ReaderPrefs, header_view};
use crate::{MailboxError, MailboxService, display_name};

/// The stored facts `message_detail` starts from.
struct Row {
    date: i64,
    /// The header from the stored envelope, for a message without a body.
    stored: HeaderView,
    blob_hash: Option<String>,
    tags: Vec<String>,
    attachments: Vec<StoredAttachment>,
    prefs: ReaderPrefs,
    info: MessageInfo,
}

impl MailboxService {
    // ANCHOR: message_detail
    /// The header fields, body choice, attachments, part outline and remote
    /// content summary of one message (`allowed_this_session`: "Show once"). The body itself loads through `mrv://` (5.3). A message whose
    /// body isn't stored yet has an empty outline and no body.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownMessage`] if there is no such message;
    /// [`MailboxError::Store`] if it can't be read.
    pub async fn message_detail(
        &self,
        id: MessageId,
        allowed_this_session: bool,
    ) -> Result<MessageDetail, MailboxError> {
        let row = self.readers().read(move |conn| read_row(conn, id)).await?;
        let row = row.ok_or(MailboxError::UnknownMessage(id))?;
        let raw = match row
            .blob_hash
            .as_deref()
            .and_then(|h| h.parse::<BlobHash>().ok())
        {
            Some(hash) => self.blobs().get(&hash)?,
            None => Vec::new(),
        };
        let message = MessageParser::new().parse(&raw);
        let tree = message.as_ref().map(build_part_tree);
        let mut header = match message.as_ref() {
            Some(m) => header_view(m, row.date.saturating_mul(1000), row.prefs.show_all_headers),
            None => row.stored.clone(),
        };
        header.tags = row.tags;
        let parsed = message.as_ref().zip(tree.as_ref());
        let remote = self
            .remote_summary(id, parsed, allowed_this_session)
            .await?;
        Ok(MessageDetail {
            id,
            header,
            body: body_info(tree.as_ref(), row.prefs.prefer_plaintext),
            attachments: row.attachments.into_iter().map(attachment_view).collect(),
            part_outline: tree.as_ref().map_or_default(outline),
            remote,
            info: row.info,
        })
    }
    // ANCHOR_END: message_detail
}

fn read_row(
    conn: &rusqlite::Connection,
    id: MessageId,
) -> Result<Option<Row>, mrv_store::StoreError> {
    let found = conn
        .query_row(
            "SELECT date, blob_hash, size, rfc_message_id, body_state FROM messages WHERE id = ?1",
            [id.0],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get(1)?,
                    r.get::<_, i64>(2)?,
                    r.get(3)?,
                    r.get::<_, i64>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((date, blob_hash, size, message_id, body_state)) = found else {
        return Ok(None);
    };
    let info = MessageInfo {
        folders: folder_names(conn, id)?,
        body: match body_state {
            0 | 1 => BodyAvailability::Headers,
            2 => BodyAvailability::Partial,
            _ => BodyAvailability::Full,
        },
        size: u64::try_from(size).unwrap_or(0),
        message_id,
    };
    let attachments = attachments_of(conn, id)?;
    let prefs = ReaderPrefs::load(conn)?;
    let tags = tag_labels(conn, id)?;
    Ok(Some(Row {
        date,
        stored: stored_header(conn, id, date.saturating_mul(1000))?,
        blob_hash,
        tags,
        attachments,
        prefs,
        info,
    }))
}

/// The names of the folders a message is filed in, in folder order.
fn folder_names(
    conn: &rusqlite::Connection,
    id: MessageId,
) -> Result<Vec<String>, mrv_store::StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT f.name FROM message_locations l JOIN folders f ON f.id = l.folder_id
         WHERE l.message_id = ?1 ORDER BY f.sort_order, f.name",
    )?;
    let rows = stmt.query_map([id.0], |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The labels of a message's tags, in the tags' order.
fn tag_labels(
    conn: &rusqlite::Connection,
    id: MessageId,
) -> Result<Vec<String>, mrv_store::StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT t.label FROM message_tags mt JOIN tags t ON t.id = mt.tag_id
         WHERE mt.message_id = ?1 ORDER BY t.sort_order, t.label",
    )?;
    let rows = stmt.query_map([id.0], |r| r.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn body_info(tree: Option<&PartNode>, prefer_plaintext: bool) -> BodyInfo {
    let choice = tree.map_or(BodyChoice::None, |t| select_body(t, prefer_plaintext));
    let (kind, part_id) = match choice {
        BodyChoice::Html(id) => (BodyKind::Html, Some(id.to_string())),
        BodyChoice::Plain(id) => (BodyKind::Plain, Some(id.to_string())),
        BodyChoice::None => (BodyKind::None, None),
    };
    BodyInfo { kind, part_id }
}

fn attachment_view(stored: StoredAttachment) -> AttachmentView {
    let file_name = display_name(&stored);
    let f = stored.fields;
    AttachmentView {
        id: stored.id,
        file_name,
        part_id: f.part_id,
        content_type: f.mime_type,
        size: f.size,
        content_id: f.content_id,
        is_inline: f.is_inline,
    }
}

/// Every part, depth-first, with its depth below the root.
#[must_use]
pub fn outline(tree: &PartNode) -> Vec<PartOutline> {
    let mut out = Vec::new();
    push_outline(tree, 0, &mut out);
    out
}

fn push_outline(node: &PartNode, depth: u32, out: &mut Vec<PartOutline>) {
    out.push(PartOutline {
        part_id: node.id.to_string(),
        depth,
        content_type: node.content_type.clone(),
        size: node.decoded_size,
        file_name: node.filename.clone(),
    });
    for child in &node.children {
        push_outline(child, depth + 1, out);
    }
}
