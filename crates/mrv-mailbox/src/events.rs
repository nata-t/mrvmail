use mrv_types::{FolderId, MessageId, ViewHandle};

// ANCHOR: mailbox_events
/// Where the mailbox announces changes. `mrv-core` implements it on its event
/// bus as `CoreEvent::MessagesIngested` and `CoreEvent::FolderCountsChanged`;
/// this crate sits below the core, so it can't name `CoreEvent` itself.
pub trait MailboxEvents: Send + Sync {
    /// New messages are committed. The indexing pipeline and the AI hooks
    /// start from here (09-ai-readiness).
    fn messages_ingested(&self, ids: &[MessageId]);
    /// These folders' total or unread counts changed.
    fn folder_counts_changed(&self, folder_ids: &[FolderId]);
    /// These open views were rebuilt; the UI should refetch their windows.
    fn views_changed(&self, _views: &[ViewHandle]) {}
    /// These messages were deleted here because the server no longer has
    /// them (a sync); open views drop their rows.
    fn messages_removed(&self, _ids: &[MessageId]) {}
    /// These messages' flags or tags changed from the server side.
    fn messages_changed(&self, _ids: &[MessageId]) {}
}
// ANCHOR_END: mailbox_events

/// Drops every event, for callers with nobody listening.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoEvents;

impl MailboxEvents for NoEvents {
    fn messages_ingested(&self, _ids: &[MessageId]) {}
    fn folder_counts_changed(&self, _folder_ids: &[FolderId]) {}
}
