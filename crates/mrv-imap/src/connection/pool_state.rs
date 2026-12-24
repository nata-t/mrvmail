//! The pool's bookkeeping and its choice of connection, from
//! `nsImapIncomingServer::GetImapConnection`. No I/O here.
use std::collections::VecDeque;

use tokio::sync::oneshot;
use tokio::time::Instant;

use super::connect::ImapConnection;
use super::pool_limits::PoolLimits;

/// What a checkout is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
    /// Work in this mailbox (a selected-state command).
    Mailbox(String),
    /// Work that needs no mailbox: LIST, STATUS, CREATE…
    AnyAuthenticated,
}

/// A free connection (boxed: a connection is large and moves around), with
/// when it was last used.
pub(crate) struct Idle {
    pub(crate) conn: Box<ImapConnection>,
    pub(crate) since: Instant,
}

/// What a waiting checkout is handed.
pub(crate) enum Handoff {
    Conn(Idle),
    /// A connection went away: there's room to open one.
    Slot,
}

pub(crate) struct Waiter {
    pub(crate) purpose: Purpose,
    pub(crate) sender: oneshot::Sender<Handoff>,
}

/// What `choose` decided.
pub(crate) enum Choice {
    Take(Idle),
    Open,
    Wait,
}

pub(crate) struct PoolState {
    pub(crate) limit: usize,
    pub(crate) limits: PoolLimits,
    /// Free connections, oldest first.
    pub(crate) idle: Vec<Idle>,
    /// Connections open, free or checked out.
    pub(crate) open: usize,
    /// The mailbox each checked-out connection is working in.
    pub(crate) busy: Vec<(u64, Option<String>)>,
    pub(crate) waiters: VecDeque<Waiter>,
}

fn is_inbox(name: Option<&str>) -> bool {
    name.is_some_and(|n| n.eq_ignore_ascii_case("INBOX"))
}

fn same_mailbox(a: Option<&str>, b: &str) -> bool {
    match a {
        Some(a) if is_inbox(Some(b)) => is_inbox(Some(a)),
        Some(a) => a == b,
        None => false,
    }
}

impl PoolState {
    pub(crate) fn new(limits: PoolLimits) -> Self {
        Self {
            limit: limits.max_connections.max(1),
            limits,
            idle: Vec::new(),
            open: 0,
            busy: Vec::new(),
            waiters: VecDeque::new(),
        }
    }

    /// Closes free connections idle for `idle_drop`, checked on each
    /// checkout as `GetImapConnection` does.
    pub(crate) fn drop_expired(&mut self) {
        let before = self.idle.len();
        let limit = self.limits.idle_drop;
        self.idle.retain(|idle| idle.since.elapsed() < limit);
        self.open -= before - self.idle.len();
    }

    /// Thunderbird keeps the INBOX connection for INBOX (and IDLE, Phase
    /// 10) unless only one connection is allowed.
    pub(crate) fn may_use(&self, conn: &ImapConnection, purpose: &Purpose) -> bool {
        let reserved = self.limit > 1 && is_inbox(conn.selected());
        match purpose {
            Purpose::AnyAuthenticated => true,
            Purpose::Mailbox(name) => !reserved || is_inbox(Some(name)),
        }
    }

    // ANCHOR: choose
    /// The next step for a checkout: an idle connection already in the
    /// mailbox; wait for a busy one that is; open a new one while under the
    /// limit (for a mailbox, even when a free one exists: it keeps the
    /// other mailbox selected); take a free one, preferring one with no
    /// mailbox; or wait.
    pub(crate) fn choose(&mut self, purpose: &Purpose) -> Choice {
        if let Purpose::Mailbox(name) = purpose {
            if let Some(index) = self
                .idle
                .iter()
                .rposition(|i| same_mailbox(i.conn.selected(), name))
            {
                return Choice::Take(self.idle.remove(index));
            }
            if self
                .busy
                .iter()
                .any(|(_, busy)| same_mailbox(busy.as_deref(), name))
            {
                return Choice::Wait;
            }
        }
        let free = self.free_index(purpose);
        if self.open < self.limit && (free.is_none() || matches!(purpose, Purpose::Mailbox(_))) {
            self.open += 1;
            return Choice::Open;
        }
        match free {
            Some(index) => Choice::Take(self.idle.remove(index)),
            None => Choice::Wait,
        }
    }
    // ANCHOR_END: choose

    /// The newest usable free connection, one with no mailbox first.
    fn free_index(&self, purpose: &Purpose) -> Option<usize> {
        let usable = |i: &Idle| self.may_use(&i.conn, purpose);
        let unselected = self
            .idle
            .iter()
            .rposition(|i| usable(i) && i.conn.selected().is_none());
        unselected.or_else(|| self.idle.iter().rposition(usable))
    }

    /// A connection came back: to the first waiter that may use it, else
    /// to the free list.
    pub(crate) fn give_back(&mut self, mut idle: Idle) {
        while let Some(index) = self
            .waiters
            .iter()
            .position(|w| self.may_use(&idle.conn, &w.purpose))
        {
            let Some(waiter) = self.waiters.remove(index) else {
                break;
            };
            match waiter.sender.send(Handoff::Conn(idle)) {
                // The waiter gave up; try the next one.
                Err(Handoff::Conn(back)) => idle = back,
                Ok(()) | Err(Handoff::Slot) => return,
            }
        }
        self.idle.push(idle);
    }

    /// A connection is gone: one fewer open, and a waiter may open one.
    pub(crate) fn forget(&mut self) {
        self.open = self.open.saturating_sub(1);
        while let Some(waiter) = self.waiters.pop_front() {
            if waiter.sender.send(Handoff::Slot).is_ok() {
                self.open += 1;
                return;
            }
        }
    }
}
