//! A bounded set of connections per account and server, reused by
//! Thunderbird's rules (`nsImapIncomingServer::GetImapConnection`).
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;

use super::connect::ImapConnection;
use super::pool_state::{Choice, Handoff, Idle, PoolState, Purpose, Waiter};
use super::pooled::PooledConn;
use crate::ImapError;

/// Opens a signed-in, set-up connection: connect, `authenticate`,
/// `after_authenticated`. The account supervisor (8.6.5) provides it.
#[async_trait::async_trait]
pub trait Connector: Send + Sync {
    /// # Errors
    ///
    /// Whatever connecting or signing in failed with.
    async fn open(&self) -> Result<ImapConnection, ImapError>;
}

pub(crate) struct Shared {
    state: Mutex<PoolState>,
    connector: Box<dyn Connector>,
    next_id: AtomicU64,
}

impl Shared {
    pub(crate) fn state(&self) -> MutexGuard<'_, PoolState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The connection pool of one server. Cloning shares it.
#[derive(Clone)]
pub struct ImapPool {
    shared: Arc<Shared>,
}

/// What a checkout does once the lock is released.
enum Next {
    Take(Idle),
    Open,
    Wait(oneshot::Receiver<Handoff>),
}

impl ImapPool {
    /// A pool that opens at most `limit` connections.
    pub fn new(connector: impl Connector + 'static, limit: usize) -> Self {
        let shared = Shared {
            state: Mutex::new(PoolState::new(limit)),
            connector: Box::new(connector),
            next_id: AtomicU64::new(1),
        };
        Self {
            shared: Arc::new(shared),
        }
    }

    // ANCHOR: checkout
    /// A connection for `purpose`, waiting in line when all are busy.
    ///
    /// # Errors
    ///
    /// When a new connection was needed and couldn't be opened.
    pub async fn checkout(&self, purpose: Purpose) -> Result<PooledConn, ImapError> {
        let next = self.next_step(&purpose);
        let handoff = match next {
            Next::Take(idle) => return Ok(self.lease(*idle.conn, &purpose)),
            Next::Open => return self.open(&purpose).await,
            Next::Wait(receiver) => receiver.await,
        };
        match handoff {
            Ok(Handoff::Conn(idle)) => Ok(self.lease(*idle.conn, &purpose)),
            Ok(Handoff::Slot) => self.open(&purpose).await,
            Err(_) => Err(ImapError::protocol("connection pool closed")),
        }
    }
    // ANCHOR_END: checkout

    /// Decides under the lock, so a connection given back can't slip past
    /// a checkout that is about to wait.
    fn next_step(&self, purpose: &Purpose) -> Next {
        let mut state = self.shared.state();
        match state.choose(purpose) {
            Choice::Take(idle) => Next::Take(idle),
            Choice::Open => Next::Open,
            Choice::Wait => {
                let (sender, receiver) = oneshot::channel();
                state.waiters.push_back(Waiter {
                    purpose: purpose.clone(),
                    sender,
                });
                Next::Wait(receiver)
            }
        }
    }

    async fn open(&self, purpose: &Purpose) -> Result<PooledConn, ImapError> {
        match self.shared.connector.open().await {
            Ok(conn) => Ok(self.lease(conn, purpose)),
            Err(error) => {
                self.shared.state().forget();
                Err(error)
            }
        }
    }

    fn lease(&self, conn: ImapConnection, purpose: &Purpose) -> PooledConn {
        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let mailbox = match purpose {
            Purpose::Mailbox(name) => Some(name.clone()),
            Purpose::AnyAuthenticated => conn.selected().map(str::to_owned),
        };
        self.shared.state().busy.push((id, mailbox));
        PooledConn::new(conn, Arc::clone(&self.shared), id)
    }

    /// Connections open now, free or checked out.
    #[must_use]
    pub fn open_count(&self) -> usize {
        self.shared.state().open
    }
}

/// Gives a connection back when its lease ends, or forgets a broken one.
pub(crate) fn release(shared: &Shared, id: u64, conn: Option<ImapConnection>) {
    let mut state = shared.state();
    state.busy.retain(|(busy, _)| *busy != id);
    match conn.filter(ImapConnection::is_usable) {
        Some(conn) => state.give_back(Idle {
            conn: Box::new(conn),
        }),
        None => state.forget(),
    }
}

#[cfg(test)]
#[path = "pool_tests.rs"]
mod tests;
