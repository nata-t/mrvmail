//! The tray badge's count (10.5.2): folder counts, the folder tree, the
//! account list and the inbox-only setting move it; the mailbox follower
//! debounces the changes and `CoreEvent::UnreadTotalChanged` reports it.
use mrv_mailbox::{COUNT_INBOX_ONLY, MailboxService, follow_unread_total};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::{Core, CoreEvent, EventBus};

impl Core {
    /// Reports the unread total at once and after every change, until the
    /// core closes. The caller spawns it on its runtime, as with
    /// [`Core::run_notifier`].
    pub fn follow_unread_total(&self) -> impl Future<Output = ()> + Send + 'static {
        follow(self.mailbox.clone(), self.events.clone())
    }
}

// ANCHOR: follow_unread_badge
async fn follow(mailbox: MailboxService, events: EventBus) {
    let (ticks, ticked) = watch::channel(0u64);
    let heard = events.subscribe();
    let report = move |count| events.emit(CoreEvent::UnreadTotalChanged { count });
    tokio::join!(
        follow_unread_total(mailbox, ticked, report),
        listen(heard, ticks),
    );
}
// ANCHOR_END: follow_unread_badge

/// Turns the events that can move the count into ticks of `changed`; ends
/// (and so ends the follower) when the bus closes.
async fn listen(
    mut heard: tokio::sync::broadcast::Receiver<CoreEvent>,
    changed: watch::Sender<u64>,
) {
    loop {
        match heard.recv().await {
            Ok(event) if moves_count(&event) => changed.send_modify(|n| *n += 1),
            // Missed events may have moved it: count again.
            Err(RecvError::Lagged(_)) => changed.send_modify(|n| *n += 1),
            Ok(_) => {}
            Err(RecvError::Closed) => return,
        }
    }
}

fn moves_count(event: &CoreEvent) -> bool {
    match event {
        CoreEvent::FolderCountsChanged { .. }
        | CoreEvent::FolderTreeChanged { .. }
        | CoreEvent::AccountsChanged => true,
        CoreEvent::SettingChanged { key, .. } => key == COUNT_INBOX_ONLY,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::FolderId;

    use super::*;

    #[test]
    fn counts_folders_accounts_and_the_scope_setting_only() {
        let counts = CoreEvent::FolderCountsChanged {
            folder_ids: vec![FolderId(1)],
        };
        assert!(moves_count(&counts));
        assert!(moves_count(&CoreEvent::AccountsChanged));
        let scope = |key: &str| CoreEvent::SettingChanged {
            scope: "app".into(),
            key: key.into(),
        };
        assert!(moves_count(&scope(COUNT_INBOX_ONLY)));
        assert!(!moves_count(&scope("notifications.play_sound")));
        assert!(!moves_count(&CoreEvent::UnreadTotalChanged { count: 3 }));
    }
}
