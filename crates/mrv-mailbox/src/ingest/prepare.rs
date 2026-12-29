use mrv_mime::{ParsedHeaders, parse_headers, status_flags, strip_reply_prefixes, tag_keys};
use mrv_store::{BlobHash, BlobStore, BodyState, Finished, PendingBlob};
use mrv_types::MessageFlags;
use rayon::prelude::*;

use super::body_summary::body_summary;
use super::sender_name::sender_name;
use super::{HeaderOnlyMessage, PrepareContext, PreparedMessage, RawMessage};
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
    let blob_hash = blobs.put(&message.raw)?;
    Ok(with_blob(message, blob_hash, ctx))
}
// ANCHOR_END: prepare_message

/// The row for `message`, whose bytes are stored under `blob_hash`.
fn with_blob(message: &RawMessage, blob_hash: BlobHash, ctx: &PrepareContext) -> PreparedMessage {
    let headers = parse_headers(&message.raw);
    let flags = status_flags(&headers) | message.flags;
    let fallback = message.fallback_date.unwrap_or(ctx.received_at);
    let keywords = tag_keys(&headers);
    let mut prepared = from_parsed(headers, flags, fallback, ctx);
    prepared.keywords = keywords;
    prepared.size = message.raw.len() as u64;
    prepared.body_state = BodyState::Full;
    prepared.blob_hash = Some(blob_hash.to_string());
    let summary = body_summary(&message.raw);
    prepared.has_attachments = summary.has_attachments;
    prepared.summary = Some(summary);
    prepared
}

impl PreparedMessage {
    // ANCHOR: from_headers
    /// A message known only by its headers, as a server sync delivers them
    /// before bodies. It has no blob: commit writes `body_state = 1`
    /// (headers) and a NULL `blob_hash`, and the body is fetched later.
    #[must_use]
    pub fn from_headers(message: HeaderOnlyMessage, ctx: &PrepareContext) -> Self {
        let fallback = message.fallback_date.unwrap_or(ctx.received_at);
        let mut prepared = from_parsed(message.headers, message.flags, fallback, ctx);
        prepared.keywords = message.keywords;
        prepared.size = message.size;
        prepared
    }
    // ANCHOR_END: from_headers
}

/// The fields every ingest path derives the same way. `HasRe` always comes
/// from the subject, overriding any stored bit, as in Thunderbird.
fn from_parsed(
    headers: ParsedHeaders,
    flags: MessageFlags,
    fallback_date: i64,
    ctx: &PrepareContext,
) -> PreparedMessage {
    let subject = headers.subject.as_deref().unwrap_or_default();
    let (subject_key, has_re) = strip_reply_prefixes(subject, &ctx.localized_re);
    let mut flags = flags - MessageFlags::RUNTIME_ONLY;
    flags.set(MessageFlags::HAS_RE, has_re);
    PreparedMessage {
        date: headers.date_or(fallback_date),
        received_at: ctx.received_at,
        sender_name: headers.sender.as_deref().and_then(sender_name),
        subject_key,
        size: 0,
        flags,
        priority: headers.priority.map(|p| p as u8),
        has_attachments: headers.has_attachment_hint,
        keywords: Vec::new(),
        body_state: BodyState::Headers,
        blob_hash: None,
        summary: None,
        rfc_message_id: headers.message_id,
        references: headers.references,
        sender: headers.sender,
        recipients: headers.recipients,
        cc_list: headers.cc_list,
        bcc_list: headers.bcc_list,
        reply_to: headers.reply_to,
        subject: headers.subject,
    }
}

// ANCHOR: prepare_all
/// Prepares many messages on rayon's thread pool, keeping their order. Their
/// blobs are written unsynced and then made durable together (`settle`), one
/// pair of filesystem syncs for the whole batch instead of two per message.
/// No message is returned before its blob is on disk.
#[must_use]
pub fn prepare_all(
    messages: &[RawMessage],
    blobs: &BlobStore,
    ctx: &PrepareContext,
) -> Vec<Result<PreparedMessage, MailboxError>> {
    let written: Vec<Result<(PreparedMessage, Option<PendingBlob>), MailboxError>> = messages
        .par_iter()
        .map(|m| {
            let finished = blobs.put_unsynced(&m.raw)?;
            let prepared = with_blob(m, finished.hash(), ctx);
            Ok(match finished {
                Finished::Present(_) => (prepared, None),
                Finished::Pending(pending) => (prepared, Some(pending)),
            })
        })
        .collect();
    let mut pending = Vec::new();
    let mut prepared = Vec::with_capacity(written.len());
    for result in written {
        prepared.push(result.map(|(message, blob)| {
            pending.extend(blob);
            message
        }));
    }
    if let Err(error) = blobs.settle(pending) {
        // Nothing is durable, so nothing may be committed.
        let failed = error.to_string();
        return prepared
            .into_iter()
            .map(|r| r.and_then(|_| Err(MailboxError::BlobsNotSaved(failed.clone()))))
            .collect();
    }
    prepared
}
// ANCHOR_END: prepare_all
