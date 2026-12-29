//! `UID SEARCH ALL`: every UID in the selected mailbox, for the first sync
//! and for finding expunges without QRESYNC.
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::core::Vec1;
use imap_next::imap_types::response::Data;
use imap_next::imap_types::search::SearchKey;
use mrv_types::UidSet;

use crate::{ImapConnection, ImapError};

/// The UIDs of every message in the selected mailbox.
///
/// # Errors
///
/// [`ImapError::No`] or [`ImapError::Bad`] when the server refuses;
/// connection errors as they happen.
pub async fn search_all_uids(conn: &mut ImapConnection) -> Result<UidSet, ImapError> {
    let command = CommandBody::Search {
        charset: None,
        criteria: Vec1::from(SearchKey::All),
        uid: true,
    };
    let completed = conn.execute_ok(command).await?;
    let mut uids = UidSet::new();
    for data in &completed.data {
        if let Data::Search(found, _) = data {
            uids.extend(found.iter().map(|uid| uid.get()));
        }
    }
    Ok(uids)
}
