//! Reading what the notification rules need from the store, and saving the
//! newest notified date per folder (`_saveNotificationTime`, 10.4.3).
use mrv_store::{SettingScope, StoreError, list_settings, set_folder_property};
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, params};

use super::{NoticeMessage, NoticeSource, NotifyBatch, NotifyFolder, NotifyInput, NotifyMessage};

const NEWEST: &str = "notify.newest_notified_at";

// ANCHOR: load_input
/// The copies of `ids` that still carry `New` (imported mail never does),
/// their folders Inbox first, and the accounts with `biff.notify` off.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails.
pub(crate) fn load_input(conn: &Connection, ids: &[MessageId]) -> Result<NotifyInput, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT m.id, l.folder_id, m.flags, m.date, \
         (SELECT value FROM message_properties p WHERE p.message_id = m.id AND p.name = 'junkscore') \
         FROM messages m JOIN message_locations l ON l.message_id = m.id \
         WHERE m.id = ?1 AND (m.flags & ?2) != 0",
    )?;
    let mut messages = Vec::new();
    for id in ids {
        let rows = stmt.query_map(params![id.0, MessageFlags::NEW.bits()], |row| {
            Ok(NotifyMessage {
                id: MessageId(row.get(0)?),
                folder: FolderId(row.get(1)?),
                flags: MessageFlags::from_bits_retain(row.get(2)?),
                date: row.get(3)?,
                junk_score: row.get(4)?,
            })
        })?;
        messages.extend(rows.collect::<Result<Vec<_>, _>>()?);
    }
    let folders = load_folders(conn, &messages)?;
    let silent_accounts = silent_accounts(conn, &folders)?;
    Ok(NotifyInput {
        messages,
        folders,
        silent_accounts,
    })
}
// ANCHOR_END: load_input

fn load_folders(
    conn: &Connection,
    messages: &[NotifyMessage],
) -> Result<Vec<NotifyFolder>, StoreError> {
    let mut ids: Vec<FolderId> = messages.iter().map(|m| m.folder).collect();
    ids.sort_by_key(|f| f.0);
    ids.dedup();
    let mut stmt = conn.prepare_cached(
        "SELECT f.account_id, f.flags, \
         (SELECT value FROM folder_properties p WHERE p.folder_id = f.id AND p.name = ?2) \
         FROM folders f WHERE f.id = ?1",
    )?;
    let mut folders = Vec::new();
    for id in ids {
        let row = stmt
            .query_row(params![id.0, NEWEST], |row| {
                Ok(NotifyFolder {
                    id,
                    account: AccountId(row.get(0)?),
                    flags: FolderFlags::from_bits_retain(row.get(1)?),
                    newest_notified: row.get(2)?,
                })
            })
            .optional()?;
        folders.extend(row);
    }
    folders.sort_by_key(|f| (!f.flags.contains(FolderFlags::INBOX), f.id.0));
    Ok(folders)
}

fn silent_accounts(
    conn: &Connection,
    folders: &[NotifyFolder],
) -> Result<Vec<AccountId>, StoreError> {
    let mut silent = Vec::new();
    for account in folders.iter().map(|f| f.account) {
        let stored = list_settings(conn, &SettingScope::Account(account))?;
        let off = stored
            .iter()
            .any(|(key, value)| key == "biff.notify" && value.trim() == "false");
        if off && !silent.contains(&account) {
            silent.push(account);
        }
    }
    Ok(silent)
}

/// Remembers the newest date announced in each folder.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a write fails.
pub(crate) fn save_newest(conn: &Connection, batches: &[NotifyBatch]) -> Result<(), StoreError> {
    for batch in batches {
        set_folder_property(conn, batch.folder, NEWEST, &Value::Integer(batch.newest))?;
    }
    Ok(())
}

/// The account name, the count and the newest message's text for a batch.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if a query fails or the newest message is gone.
pub(crate) fn load_source(
    conn: &Connection,
    batch: &NotifyBatch,
) -> Result<NoticeSource, StoreError> {
    let account_name: String = conn.query_row(
        "SELECT display_name FROM accounts WHERE id = ?1",
        [batch.account.0],
        |row| row.get(0),
    )?;
    let newest = batch.messages[0];
    let newest = conn.query_row(
        "SELECT COALESCE(NULLIF(sender_name, ''), sender, ''), COALESCE(subject, ''), \
         COALESCE(snippet, '') FROM messages WHERE id = ?1",
        [newest.0],
        |row| {
            Ok(NoticeMessage {
                id: newest,
                sender: row.get(0)?,
                subject: row.get(1)?,
                preview: row.get(2)?,
            })
        },
    )?;
    Ok(NoticeSource {
        account: batch.account,
        account_name,
        count: batch.messages.len(),
        newest,
    })
}
