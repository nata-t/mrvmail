use mrv_mime::{parse_headers, status_flags, strip_reply_prefixes, tag_keys};
use mrv_store::{BlobStore, BodyState};
use mrv_types::MessageFlags;
use rayon::prelude::*;

use super::sender_name::sender_name;
use super::{PrepareContext, PreparedMessage, RawMessage};
use crate::MailboxError;

// ANCHOR: prepare_message
/// Parses one raw message and stores its bytes in the blob store. This is
/// the slow, parallel half of ingest; nothing touches the database yet.
///
/// # Errors
///
/// [`MailboxError::Store`] if the blob can't be written.
pub fn prepare_message(
    message: &RawMessage,
    blobs: &BlobStore,
    ctx: &PrepareContext,
) -> Result<PreparedMessage, MailboxError> {
    let raw = &message.raw;
    let headers = parse_headers(raw);
    let blob_hash = blobs.put(raw)?;
    let subject = headers.subject.clone().unwrap_or_default();
    let (subject_key, has_re) = strip_reply_prefixes(&subject, &ctx.localized_re);
    let mut flags = status_flags(&headers) | message.flags;
    flags.set(MessageFlags::HAS_RE, has_re);
    flags.set(MessageFlags::OFFLINE, false);
    Ok(PreparedMessage {
        date: headers.date_or(message.fallback_date.unwrap_or(ctx.received_at)),
        received_at: ctx.received_at,
        sender_name: headers.sender.as_deref().and_then(sender_name),
        subject_key,
        size: raw.len() as u64,
        flags,
        priority: headers.priority.map(|p| p as u8),
        has_attachments: headers.has_attachment_hint,
        keywords: tag_keys(&headers),
        body_state: BodyState::Full,
        blob_hash: Some(blob_hash.to_string()),
        rfc_message_id: headers.message_id,
        references: headers.references,
        sender: headers.sender,
        recipients: headers.recipients,
        cc_list: headers.cc_list,
        bcc_list: headers.bcc_list,
        reply_to: headers.reply_to,
        subject: headers.subject,
    })
}
// ANCHOR_END: prepare_message

/// Prepares many messages on rayon's thread pool, keeping their order.
#[must_use]
pub fn prepare_all(
    messages: &[RawMessage],
    blobs: &BlobStore,
    ctx: &PrepareContext,
) -> Vec<Result<PreparedMessage, MailboxError>> {
    messages
        .par_iter()
        .map(|m| prepare_message(m, blobs, ctx))
        .collect()
}
