/// Where accounts announce changes. `mrv-core` implements it on its event bus
/// as `CoreEvent::AccountsChanged`; this crate sits below the core, so it
/// can't name `CoreEvent` itself (as `MailboxEvents`).
pub trait AccountEvents: Send + Sync {
    /// An account was added, edited or removed.
    fn accounts_changed(&self);
}

/// Drops every event, for callers with nobody listening.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoEvents;

impl AccountEvents for NoEvents {
    fn accounts_changed(&self) {}
}
