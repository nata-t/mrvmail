//! Following the badge count: changes are debounced, and a change heard
//! while counting runs one more count, so rapid changes end with the latest
//! value (the "pending update" guard of `_updateUnreadCount`).
use std::time::Duration;

use tokio::sync::watch;

use crate::MailboxService;

/// Changes closer together than this are counted once.
pub const UNREAD_DEBOUNCE: Duration = Duration::from_millis(500);

// ANCHOR: follow_unread_total
/// Reports the total at once, then after each burst of `changes` whenever
/// it differs from the last report. Ends when the sender is dropped.
pub async fn follow_unread_total(
    mailbox: MailboxService,
    mut changes: watch::Receiver<u64>,
    mut report: impl FnMut(u32) + Send,
) {
    let mut last = None;
    loop {
        match mailbox.unread_total().await {
            Ok(total) if last != Some(total) => {
                last = Some(total);
                report(total);
            }
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, "couldn't count unread mail"),
        }
        if changes.changed().await.is_err() {
            return;
        }
        tokio::time::sleep(UNREAD_DEBOUNCE).await;
        // Marks the burst as seen; a change after this point (while
        // counting) makes `changed` return at once on the next turn.
        changes.borrow_and_update();
    }
}
// ANCHOR_END: follow_unread_total
