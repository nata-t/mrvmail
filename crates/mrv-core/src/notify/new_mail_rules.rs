//! Which new messages get a desktop notification (10.4.3), the rules of
//! `MailNotificationManager.sys.mjs`: `_getFirstRealFolderWithNewMail`
//! (the Inbox, or a folder with no special role that isn't virtual) and
//! `_getNewMsgKeysNotNotified` (never twice for the same message).
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId};

/// A junk score at or above this marks a message as junk (Phase 17).
pub const JUNK_SCORE: i64 = 50;

/// What the rules need to know about one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifyFolder {
    pub id: FolderId,
    pub account: AccountId,
    pub flags: FolderFlags,
    /// `notify.newest_notified_at`: the newest `Date` (Unix s) notified.
    pub newest_notified: Option<i64>,
}

/// One copy of a newly committed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifyMessage {
    pub id: MessageId,
    pub folder: FolderId,
    pub flags: MessageFlags,
    /// The `Date` header, Unix seconds.
    pub date: i64,
    /// `message_properties.junkscore`, when a classifier or header set it.
    pub junk_score: Option<i64>,
}

/// Everything the rules look at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotifyInput {
    pub messages: Vec<NotifyMessage>,
    /// The folders, Inbox first: a message in several gets one notice.
    pub folders: Vec<NotifyFolder>,
    /// Accounts with `biff.notify` off.
    pub silent_accounts: Vec<AccountId>,
}

/// The messages of one folder to announce, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifyBatch {
    pub account: AccountId,
    pub folder: FolderId,
    pub messages: Vec<MessageId>,
    /// The newest `Date` among them, saved as `notify.newest_notified_at`.
    pub newest: i64,
}

// ANCHOR: notifiable_messages
/// One batch per folder with something to announce, in folder order.
#[must_use]
pub fn notifiable_messages(input: &NotifyInput) -> Vec<NotifyBatch> {
    let mut announced: Vec<MessageId> = Vec::new();
    let mut batches = Vec::new();
    for folder in input.folders.iter().filter(|f| notifies(f, input)) {
        let mut picked: Vec<&NotifyMessage> = input
            .messages
            .iter()
            .filter(|m| m.folder == folder.id && qualifies(m, folder) && !announced.contains(&m.id))
            .collect();
        if picked.is_empty() {
            continue;
        }
        picked.sort_by_key(|m| std::cmp::Reverse(m.date));
        announced.extend(picked.iter().map(|m| m.id));
        batches.push(NotifyBatch {
            account: folder.account,
            folder: folder.id,
            messages: picked.iter().map(|m| m.id).collect(),
            newest: picked[0].date,
        });
    }
    batches
}
// ANCHOR_END: notifiable_messages

/// The Inbox, or a folder with no special role that isn't virtual; Gmail's
/// All Mail counts as an archive. Accounts with `biff.notify` off never do.
fn notifies(folder: &NotifyFolder, input: &NotifyInput) -> bool {
    if input.silent_accounts.contains(&folder.account) {
        return false;
    }
    let quiet = FolderFlags::SPECIAL_USE | FolderFlags::VIRTUAL | FolderFlags::ALL_MAIL;
    folder.flags.contains(FolderFlags::INBOX) || !folder.flags.intersects(quiet)
}

/// New, unread, not junk, and newer than the newest already announced.
fn qualifies(message: &NotifyMessage, folder: &NotifyFolder) -> bool {
    let new =
        message.flags.contains(MessageFlags::NEW) && !message.flags.contains(MessageFlags::READ);
    let junk = message.junk_score.is_some_and(|score| score >= JUNK_SCORE);
    let fresh = folder
        .newest_notified
        .is_none_or(|newest| message.date > newest);
    new && !junk && fresh
}

#[cfg(test)]
#[path = "new_mail_rules_tests.rs"]
mod tests;
