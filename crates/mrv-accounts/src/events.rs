use mrv_types::{AccountId, SetupId, SetupStage};

/// Where accounts announce changes. `mrv-core` implements it on its event bus
/// as `CoreEvent::AccountsChanged` and `CoreEvent::AccountSetupProgress`;
/// this crate sits below the core, so it can't name `CoreEvent` itself (as
/// `MailboxEvents`).
pub trait AccountEvents: Send + Sync {
    /// An account was added, edited or removed.
    fn accounts_changed(&self);

    /// An account setup moved to `stage`.
    fn setup_progress(&self, setup_id: SetupId, stage: SetupStage);

    /// The account's sign-in stopped working (a revoked or expired grant);
    /// the user has to sign in again.
    fn account_needs_auth(&self, account: AccountId);
}

/// Drops every event, for callers with nobody listening.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoEvents;

impl AccountEvents for NoEvents {
    fn accounts_changed(&self) {}

    fn setup_progress(&self, _setup_id: SetupId, _stage: SetupStage) {}

    fn account_needs_auth(&self, _account: AccountId) {}
}
