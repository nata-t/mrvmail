use std::collections::BTreeSet;

use mrv_store::{
    Location, NewMessage, NewThread, StoreError, ensure_tag, insert_location, insert_message,
    insert_references, insert_thread, message_ids_in_folder_with_blob, recount_folder,
    set_thread_root, tag_message, update_thread_stats,
};
use mrv_types::{AccountId, FolderId, MessageId};
use rusqlite::Connection;

use super::{LocationInput, PreparedMessage};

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
pub fn commit_chunk(
    conn: &Connection,
    account: AccountId,
    chunk: Vec<(PreparedMessage, LocationInput)>,
) -> Result<ChunkResult, StoreError> {
    let mut result = ChunkResult {
        ingested: Vec::new(),
        skipped: 0,
        folders: BTreeSet::new(),
    };
    for (message, location) in chunk {
        if let Some(hash) = &message.blob_hash
            && !message_ids_in_folder_with_blob(conn, location.folder, hash)?.is_empty()
        {
            result.skipped += 1;
            continue;
        }
        result
            .ingested
            .push(write_message(conn, account, &message, location)?);
        result.folders.insert(location.folder);
    }
    for folder in &result.folders {
        recount_folder(conn, *folder)?;
    }
    Ok(result)
}
// ANCHOR_END: commit_chunk

fn write_message(
    conn: &Connection,
    account: AccountId,
    m: &PreparedMessage,
    location: LocationInput,
) -> Result<MessageId, StoreError> {
    // TODO(phase-4.5.6): thread with JWZ instead of one thread per message.
    let thread = insert_thread(
        conn,
        &NewThread {
            account_id: account,
            root_message_id: None,
            subject_key: Some(m.subject_key.clone()),
            last_date: m.date,
        },
    )?;
    let id = insert_message(conn, &new_message(account, thread, m))?;
    set_thread_root(conn, thread, Some(id))?;
    update_thread_stats(conn, thread)?;
    insert_location(
        conn,
        &Location {
            message_id: id,
            folder_id: location.folder,
            remote_uid: location.remote_uid,
            modseq: location.modseq,
        },
    )?;
    insert_references(conn, id, &m.references)?;
    for key in &m.keywords {
        tag_message(conn, id, ensure_tag(conn, key)?)?;
    }
    Ok(id)
}

fn new_message(account: AccountId, thread: mrv_types::ThreadId, m: &PreparedMessage) -> NewMessage {
    NewMessage {
        account_id: account,
        rfc_message_id: m.rfc_message_id.clone(),
        thread_id: Some(thread),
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
