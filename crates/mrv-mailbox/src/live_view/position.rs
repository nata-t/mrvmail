//! Where a message's row is now (10.6.1): after a rebuild the UI looks up
//! the row it was anchored to, so the rows on screen stay put.
use std::collections::HashMap;

use mrv_types::{MessageId, ViewHandle};

use super::keys::RowKey;
use super::registry::touch;
use super::{LiveView, LiveViews};
use crate::{MailboxError, MailboxService};

/// Message → row index, built on the first lookup after the keys change.
pub(super) type Positions = HashMap<MessageId, u32>;

impl LiveView {
    /// Replaces the row keys; the next lookup rebuilds the positions.
    pub(super) fn set_keys(&mut self, keys: Vec<RowKey>) {
        self.keys = keys;
        self.positions = None;
    }

    // ANCHOR: position_of
    /// The index of the row that shows `message`: its own row, or the row of
    /// the thread it is the newest message of. `None` when no row shows it
    /// (a collapsed thread's older message, or one the view lost).
    pub fn position_of(&mut self, message: MessageId) -> Option<u32> {
        let keys = &self.keys;
        let positions = self.positions.get_or_insert_with(|| positions(keys));
        positions.get(&message).copied()
    }
    // ANCHOR_END: position_of
}

fn positions(keys: &[RowKey]) -> Positions {
    let mut map = Positions::with_capacity(keys.len());
    for (index, key) in (0u32..).zip(keys) {
        let message = match key {
            RowKey::Message(id) | RowKey::Thread { newest: id, .. } => *id,
            RowKey::Group { .. } => continue,
        };
        // An open thread lists its newest message again below its row:
        // the thread row comes first, and wins.
        map.entry(message).or_insert(index);
    }
    map
}

impl LiveViews {
    /// Where `message`'s row is in the view `handle` now.
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`].
    pub async fn view_position(
        &self,
        handle: ViewHandle,
        message: MessageId,
    ) -> Result<Option<u32>, MailboxError> {
        let mut registry = self.registry.lock().await;
        Ok(touch(&mut registry, handle)?.view.position_of(message))
    }
}

impl MailboxService {
    /// Where `message`'s row is in the open view `handle` (10.6.1).
    ///
    /// # Errors
    ///
    /// [`MailboxError::UnknownView`].
    pub async fn view_position(
        &self,
        handle: ViewHandle,
        message: MessageId,
    ) -> Result<Option<u32>, MailboxError> {
        self.views().view_position(handle, message).await
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::ThreadId;

    use super::*;

    #[test]
    fn headings_have_no_message_and_a_thread_row_wins() {
        let keys = [
            RowKey::Group {
                key: "today".into(),
                count: 2,
            },
            RowKey::Thread {
                thread: ThreadId(1),
                newest: MessageId(9),
            },
            RowKey::Message(MessageId(9)),
            RowKey::Message(MessageId(4)),
        ];
        let map = positions(&keys);
        assert_eq!(map.get(&MessageId(9)), Some(&1));
        assert_eq!(map.get(&MessageId(4)), Some(&3));
        assert_eq!(map.len(), 2);
    }
}
