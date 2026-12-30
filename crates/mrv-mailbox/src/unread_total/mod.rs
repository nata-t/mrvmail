//! The unread count on the tray badge (10.5.2): Thunderbird's
//! `MailNotificationService.confirmShouldCount` over every account's folders.
mod follow;

use mrv_store::{SettingScope, StoreError, get_setting};
use mrv_types::FolderFlags;
use rusqlite::{Connection, params};

use crate::{MailboxError, MailboxService};

pub use follow::{UNREAD_DEBOUNCE, follow_unread_total};

/// `mail.notification.count.inbox_only` (default `true`): only Inboxes count.
pub const COUNT_INBOX_ONLY: &str = "notifications.count_inbox_only";

// ANCHOR: counts_toward_badge
/// A mail folder that is the Inbox, or has no special role and isn't
/// virtual (Gmail's All Mail would count every message twice).
#[must_use]
pub fn counts_toward_badge(flags: FolderFlags, inbox_only: bool) -> bool {
    if flags.contains(FolderFlags::INBOX) {
        return true;
    }
    let quiet = FolderFlags::SPECIAL_USE | FolderFlags::VIRTUAL | FolderFlags::ALL_MAIL;
    !inbox_only && flags.contains(FolderFlags::MAIL) && !flags.intersects(quiet)
}
// ANCHOR_END: counts_toward_badge

impl MailboxService {
    /// The sum of `unread_count` over the folders that count toward the badge.
    ///
    /// # Errors
    ///
    /// [`MailboxError::Store`] if the database can't be read.
    pub async fn unread_total(&self) -> Result<u32, MailboxError> {
        Ok(self.readers().read(unread_total).await?)
    }
}

fn unread_total(conn: &Connection) -> Result<u32, StoreError> {
    let inbox_only = get_setting(conn, &SettingScope::App, COUNT_INBOX_ONLY)?
        .is_none_or(|value| value.trim() != "false");
    let mut stmt = conn.prepare_cached("SELECT flags, unread_count FROM folders")?;
    let rows = stmt.query_map(params![], |row| {
        Ok((
            FolderFlags::from_bits_retain(row.get(0)?),
            row.get::<_, i64>(1)?,
        ))
    })?;
    let mut total: u64 = 0;
    for row in rows {
        let (flags, unread) = row?;
        if counts_toward_badge(flags, inbox_only) {
            total += u64::try_from(unread).unwrap_or(0);
        }
    }
    Ok(u32::try_from(total).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inboxes_always_count_and_special_folders_never_do() {
        let inbox = FolderFlags::MAIL | FolderFlags::INBOX;
        assert!(counts_toward_badge(inbox, true));
        assert!(counts_toward_badge(inbox, false));
        for quiet in [
            FolderFlags::SENT_MAIL,
            FolderFlags::JUNK,
            FolderFlags::TRASH,
            FolderFlags::ARCHIVE,
            FolderFlags::ALL_MAIL,
            FolderFlags::VIRTUAL,
        ] {
            assert!(
                !counts_toward_badge(FolderFlags::MAIL | quiet, false),
                "{quiet:?}"
            );
        }
    }

    #[test]
    fn plain_folders_count_only_when_not_inbox_only() {
        assert!(!counts_toward_badge(FolderFlags::MAIL, true));
        assert!(counts_toward_badge(FolderFlags::MAIL, false));
        assert!(!counts_toward_badge(FolderFlags::empty(), false));
    }
}
