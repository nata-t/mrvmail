//! What a test tells the idling sessions of a fake server: unsolicited
//! lines (`ImapDaemon.sendUnsolicited` in `Imapd.sys.mjs`), lines before the
//! `+` or after `DONE`, and whether new messages announce themselves.
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// Shared by every session of one server, through the daemon.
#[derive(Debug, Clone, Default)]
pub struct IdleHub {
    state: Arc<Mutex<HubState>>,
}

#[derive(Debug, Default)]
struct HubState {
    idlers: Vec<(String, UnboundedSender<String>)>,
    before_continuation: Vec<String>,
    after_done: Vec<String>,
    /// New messages are not announced with `EXISTS` on their own.
    quiet: bool,
}

impl IdleHub {
    fn with<R>(&self, f: impl FnOnce(&mut HubState) -> R) -> R {
        f(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// How many sessions are idling in `mailbox` now.
    #[must_use]
    pub fn idling(&self, mailbox: &str) -> usize {
        self.with(|s| {
            s.idlers.retain(|(_, tx)| !tx.is_closed());
            s.idlers.iter().filter(|(m, _)| m == mailbox).count()
        })
    }

    /// Sends `lines` to every session idling in `mailbox`; returns how
    /// many got them.
    #[must_use]
    pub fn send_unsolicited(&self, mailbox: &str, lines: &[&str]) -> usize {
        self.with(|s| {
            s.idlers.retain(|(_, tx)| !tx.is_closed());
            let targets = s.idlers.iter().filter(|(m, _)| m == mailbox);
            targets
                .filter(|(_, tx)| lines.iter().all(|l| tx.send((*l).to_owned()).is_ok()))
                .count()
        })
    }

    /// The next IDLE sends `lines` before its `+ idling`.
    pub fn before_continuation(&self, lines: &[&str]) {
        self.with(|s| s.before_continuation = lines.iter().map(|l| (*l).to_owned()).collect());
    }

    /// The next `DONE` gets `lines` before its tagged `OK` (RFC 2177 §3).
    pub fn after_done(&self, lines: &[&str]) {
        self.with(|s| s.after_done = lines.iter().map(|l| (*l).to_owned()).collect());
    }

    /// With `quiet`, a message added while idling sends no `EXISTS`; the
    /// test sends what it wants through [`IdleHub::send_unsolicited`].
    pub fn set_quiet(&self, quiet: bool) {
        self.with(|s| s.quiet = quiet);
    }

    pub(crate) fn is_quiet(&self) -> bool {
        self.with(|s| s.quiet)
    }

    pub(crate) fn register(&self, mailbox: &str) -> UnboundedReceiver<String> {
        let (tx, rx) = unbounded_channel();
        self.with(|s| s.idlers.push((mailbox.to_owned(), tx)));
        rx
    }

    pub(crate) fn take_before_continuation(&self) -> Vec<String> {
        self.with(|s| std::mem::take(&mut s.before_continuation))
    }

    pub(crate) fn take_after_done(&self) -> Vec<String> {
        self.with(|s| std::mem::take(&mut s.after_done))
    }
}
