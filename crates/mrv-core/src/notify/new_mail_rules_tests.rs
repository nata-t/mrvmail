//! The notification rules over one account with every kind of folder.
use mrv_types::{AccountId, FolderFlags, FolderId, MessageFlags, MessageId};

use super::*;

const ACCOUNT: AccountId = AccountId(1);

fn folder(id: i64, flags: FolderFlags) -> NotifyFolder {
    NotifyFolder {
        id: FolderId(id),
        account: ACCOUNT,
        flags,
        newest_notified: None,
    }
}

fn new_mail(id: i64, folder: i64, date: i64) -> NotifyMessage {
    NotifyMessage {
        id: MessageId(id),
        folder: FolderId(folder),
        flags: MessageFlags::NEW,
        date,
        junk_score: None,
    }
}

fn input(messages: Vec<NotifyMessage>) -> NotifyInput {
    NotifyInput {
        messages,
        folders: vec![
            folder(1, FolderFlags::INBOX),
            folder(2, FolderFlags::SENT_MAIL),
            folder(3, FolderFlags::JUNK),
            folder(4, FolderFlags::VIRTUAL),
            folder(5, FolderFlags::ARCHIVE),
            folder(6, FolderFlags::empty()),
            folder(7, FolderFlags::ALL_MAIL),
        ],
        silent_accounts: vec![],
    }
}

fn announced(input: &NotifyInput) -> Vec<(i64, Vec<i64>)> {
    notifiable_messages(input)
        .into_iter()
        .map(|b| (b.folder.0, b.messages.iter().map(|m| m.0).collect()))
        .collect()
}

#[test]
fn only_the_inbox_and_ordinary_folders_notify() {
    // Inbox, Sent, Junk, a virtual folder, Archive (where a filter moved
    // message 15), a plain folder, Gmail's All Mail.
    let mail = (1..=7).map(|f| new_mail(10 + f, f, 100)).collect();
    assert_eq!(announced(&input(mail)), [(1, vec![11]), (6, vec![16])]);
}

#[test]
fn read_old_or_junk_mail_does_not_notify() {
    let mut read = new_mail(1, 1, 100);
    read.flags |= MessageFlags::READ;
    let mut old = new_mail(2, 1, 100);
    old.flags = MessageFlags::empty();
    let mut junk = new_mail(3, 1, 100);
    junk.junk_score = Some(JUNK_SCORE);
    let mut likely_fine = new_mail(4, 1, 100);
    likely_fine.junk_score = Some(JUNK_SCORE - 1);
    assert_eq!(
        announced(&input(vec![read, old, junk, likely_fine])),
        [(1, vec![4])]
    );
}

#[test]
fn a_repeat_or_older_message_is_not_announced_again() {
    let mut rules = input(vec![
        new_mail(1, 1, 100),
        new_mail(2, 1, 150),
        new_mail(3, 1, 120),
    ]);
    rules.folders[0].newest_notified = Some(120);
    let batches = notifiable_messages(&rules);
    assert_eq!(batches.len(), 1);
    assert_eq!(
        (batches[0].messages.clone(), batches[0].newest),
        (vec![MessageId(2)], 150)
    );
}

#[test]
fn a_message_in_two_folders_is_announced_once_newest_first() {
    let rules = input(vec![
        new_mail(1, 6, 100),
        new_mail(1, 1, 100),
        new_mail(2, 1, 200),
    ]);
    assert_eq!(announced(&rules), [(1, vec![2, 1])]);
}

#[test]
fn an_account_with_notifications_off_is_silent() {
    let mut rules = input(vec![new_mail(1, 1, 100)]);
    rules.silent_accounts = vec![ACCOUNT];
    assert_eq!(announced(&rules), []);
}
