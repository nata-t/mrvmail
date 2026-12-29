//! How the supervisor moves between connection states (10.3.5): each
//! input goes through [`next_state`], the new state is reported, and its
//! effects are carried out here.
use mrv_net::Connectivity;
use mrv_types::AccountStatus;
use tokio::sync::watch;

use super::account_supervisor::AccountSupervisor;
use super::connection_state::{SupervisorEffect as E, SupervisorInput, next_state};
use super::cycle::{Work, answer};
use super::retry_class::{RetryClass, classify_sync};
use crate::{BackendError, SyncError};

impl AccountSupervisor {
    // ANCHOR: apply
    /// Moves to the state `input` leads to, reports it when it changed,
    /// stops push or resets the backoff when told, and returns the effects.
    pub(super) fn apply(&mut self, input: SupervisorInput) -> Vec<E> {
        let (state, effects) = next_state(self.state, input);
        if state != self.state {
            self.connection(state);
        }
        self.state = state;
        for effect in &effects {
            match effect {
                E::StopPush => self.push.restart(),
                E::ResetBackoff => self.backoff.reset(),
                _ => {}
            }
        }
        effects
    }
    // ANCHOR_END: apply

    // ANCHOR: failed
    /// After a failed pass: wait a growing, jittered time and try again; a
    /// refused login or certificate waits for the user instead, and an
    /// offline computer for the network. A command cuts any wait short.
    pub(super) async fn failed(&mut self, error: &SyncError) -> Option<Work> {
        let text = error.to_string();
        let class = classify_sync(error);
        let wait = self.backoff.next_delay(&mut rand::rng());
        let retry_at = mrv_mailbox::unix_now() + i64::try_from(wait.as_secs()).unwrap_or(i64::MAX);
        let effects = self.apply(SupervisorInput::PassFailed { class, retry_at });
        if class == RetryClass::NeedsAuth {
            self.report(AccountStatus::NeedsAuth, Some(&text));
            self.deps.events.needs_sign_in(self.deps.account);
        } else {
            self.report(AccountStatus::Offline, Some(&text));
        }
        if effects.contains(&E::WaitForNetwork) {
            return self.offline().await;
        }
        let retry = effects.iter().any(|e| matches!(e, E::RetryAt(_)));
        tracing::info!(account = self.deps.account.0, %text, ?wait, retry, "sync failed");
        tokio::select! {
            command = self.commands.recv() => command.map(Work::from),
            () = tokio::time::sleep(wait), if retry => Some(Work::Full(None)),
            now = network_change(&mut self.network) => Some(self.network_changed(now)),
        }
    }
    // ANCHOR_END: failed

    /// A network change while waiting: offline waits for it to come back,
    /// online changes nothing.
    pub(super) fn network_changed(&mut self, now: Connectivity) -> Work {
        match now {
            Connectivity::Offline => {
                self.apply(SupervisorInput::NetworkLost);
                Work::Offline
            }
            Connectivity::Online => Work::Wake,
        }
    }

    pub(super) fn is_offline(&self) -> bool {
        *self.network.borrow() == Connectivity::Offline
    }

    // ANCHOR: offline
    /// Offline: no attempts at all until the network is back, which resets
    /// the backoff and connects at once on fresh connections. Commands are
    /// answered with an error; a folder opened in the UI is remembered.
    pub(super) async fn offline(&mut self) -> Option<Work> {
        self.report(AccountStatus::Offline, Some("offline"));
        loop {
            tokio::select! {
                command = self.commands.recv() => self.refuse(Work::from(command?)),
                now = network_change(&mut self.network) => {
                    if now == Connectivity::Online {
                        self.apply(SupervisorInput::NetworkBack);
                        self.deps.backend.reconnect();
                        return Some(Work::Full(None));
                    }
                }
            }
        }
    }
    // ANCHOR_END: offline

    fn refuse(&mut self, work: Work) {
        let offline = || SyncError::Backend(BackendError::Protocol("offline".into()));
        let _ = match work {
            Work::Full(reply) | Work::Paths(_, reply) => answer(reply, Err(offline())),
            Work::FoldersOnly(reply) => answer(reply, Err(offline())),
            Work::Folder(_, reply) => answer(reply, Err(offline())),
            Work::Focus(folder) => {
                self.clock.set_visible(folder);
                Ok(())
            }
            Work::Visible | Work::Resume | Work::Wake | Work::Offline => Ok(()),
        };
    }
}

/// The next change of the network; never, without a monitor.
pub(super) async fn network_change(network: &mut watch::Receiver<Connectivity>) -> Connectivity {
    if network.changed().await.is_err() {
        return std::future::pending().await;
    }
    *network.borrow_and_update()
}
