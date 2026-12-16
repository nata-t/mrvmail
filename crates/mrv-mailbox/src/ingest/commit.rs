use std::collections::BTreeSet;

use mrv_store::{
    Location, NewMessage, StoreError, ensure_tag, insert_location, insert_message,
    insert_references, message_ids_in_folder_with_blob, recount_folder, save_body_summary,
    tag_message,
};
use mrv_types::{AccountId, FolderId, MessageFlags, MessageId, ThreadId};
use rusqlite::Connection;

use super::{LocationInput, PreparedMessage};
use crate::{Incoming, ThreadingPrefs, refresh_threads, thread_message};

/// What one transaction wrote.
pub struct ChunkResult {
    pub ingested: Vec<MessageId>,
    pub skipped: usize,
    pub folders: BTreeSet<FolderId>,
}

// ANCHOR: commit_chunk
/// Writes one chunk inside the writer's transaction. A message whose blob is
/// already in the target folder is skipped, so importing the same mailbox
/// twice adds nothing; the check sees rows written earlier in this chunk too.
/// Each new message is threaded as it is written, and the threads the chunk
/// touched are refreshed once at the end.
pub fn commit_chunk(
    conn: &Connection,
    account: AccountId,
    chunk: Vec<(PreparedMessage, LocationInput)>,
) -> Result<ChunkResult, StoreError> {
    let prefs = ThreadingPrefs::load(conn)?;
    let mut result = ChunkResult {
        ingested: Vec::new(),
        skipped: 0,
        folders: BTreeSet::new(),
    };
    let mut touched: BTreeSet<ThreadId> = BTreeSet::new();
    for (message, location) in chunk {
        if let Some(hash) = &message.blob_hash
            && !message_ids_in_folder_with_blob(conn, location.folder, hash)?.is_empty()
        {
            result.skipped += 1;
            continue;
        }
        let id = write_message(conn, account, &message, location)?;
        touched.extend(thread_message(conn, &incoming(account, id, &message), &prefs)?.touched);
        result.ingested.push(id);
        result.folders.insert(location.folder);
    }
    refresh_threads(conn, &touched)?;
    for folder in &result.folders {
        recount_folder(conn, *folder)?;
    }
    Ok(result)
}
// ANCHOR_END: commit_chunk

/// Writes the message row (with no thread yet), its location, references
/// and tags.
fn write_message(
    conn: &Connection,
    account: AccountId,
    m: &PreparedMessage,
    location: LocationInput,
) -> Result<MessageId, StoreError> {
    let id = insert_message(conn, &new_message(account, m))?;
    let at = Location {
        message_id: id,
        folder_id: location.folder,
        remote_uid: location.remote_uid,
        modseq: location.modseq,
    };
    insert_location(conn, &at)?;
    insert_references(conn, id, &m.references)?;
    if let Some(summary) = &m.summary {
        save_body_summary(conn, id, summary)?;
    }
    for key in &m.keywords {
        tag_message(conn, id, ensure_tag(conn, key)?)?;
    }
    Ok(id)
}

fn incoming(account: AccountId, id: MessageId, m: &PreparedMessage) -> Incoming<'_> {
    Incoming {
        id,
        account,
        rfc_message_id: m.rfc_message_id.as_deref(),
        references: &m.references,
        subject_key: &m.subject_key,
        has_re: m.flags.contains(MessageFlags::HAS_RE),
        date: m.date,
    }
}

fn new_message(account: AccountId, m: &PreparedMessage) -> NewMessage {
    NewMessage {
        account_id: account,
        rfc_message_id: m.rfc_message_id.clone(),
        thread_id: None,
        date: m.date,
        received_at: m.received_at,
        sender: m.sender.clone(),
        sender_name: m.sender_name.clone(),
        recipients: m.recipients.clone(),
        cc_list: m.cc_list.clone(),
        bcc_list: m.bcc_list.clone(),
        reply_to: m.reply_to.clone(),
        subject: m.subject.clone(),
        subject_key: Some(m.subject_key.clone()),
        size: m.size,
        flags: m.flags,
        priority: m.priority,
        has_attachments: m.has_attachments,
        body_state: m.body_state,
        blob_hash: m.blob_hash.clone(),
    }
}
