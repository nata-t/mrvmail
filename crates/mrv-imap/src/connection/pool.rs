//! A bounded set of connections per account and server, reused by
//! Thunderbird's rules (`nsImapIncomingServer::GetImapConnection`).
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use imap_next::imap_types::command::CommandBody;
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::connect::ImapConnection;
use super::pool_limits::PoolLimits;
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
    /// A pool within `limits`.
    pub fn new(connector: impl Connector + 'static, limits: PoolLimits) -> Self {
        let shared = Shared {
            state: Mutex::new(PoolState::new(limits)),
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
        loop {
            let idle = match self.next_step(&purpose) {
                Next::Take(idle) => idle,
                Next::Open => return self.open(&purpose).await,
                Next::Wait(receiver) => match timed_wait(&purpose, receiver).await {
                    Ok(Handoff::Conn(idle)) => idle,
                    Ok(Handoff::Slot) => return self.open(&purpose).await,
                    Err(_) => return Err(ImapError::protocol("connection pool closed")),
                },
            };
            if let Some(conn) = self.checked(idle, &purpose).await {
                return Ok(conn);
            }
        }
    }
    // ANCHOR_END: checkout

    /// The connection on lease, after a `NOOP` if it sat free for a while;
    /// `None` when that showed it dead (it's dropped, and the caller tries
    /// again).
    async fn checked(&self, idle: Idle, purpose: &Purpose) -> Option<PooledConn> {
        let stale = idle.since.elapsed() >= self.shared.state().limits.check_after;
        let mut conn = self.lease(*idle.conn, purpose);
        if !stale {
            return Some(conn);
        }
        let started = Instant::now();
        let answered = conn.execute_ok(CommandBody::Noop).await;
        tracing::debug!(
            ms = started.elapsed().as_millis(),
            "pool: NOOP on a stale connection"
        );
        match answered {
            Ok(_) => Some(conn),
            Err(error) => {
                tracing::info!(%error, "a free IMAP connection didn't answer NOOP; dropping it");
                conn.discard();
                None
            }
        }
    }

    /// Decides under the lock, so a connection given back can't slip past
    /// a checkout that is about to wait.
    fn next_step(&self, purpose: &Purpose) -> Next {
        let mut state = self.shared.state();
        state.drop_expired();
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
        let started = Instant::now();
        let opened = self.shared.connector.open().await;
        let ms = started.elapsed().as_millis();
        tracing::debug!(
            ?purpose,
            ms,
            ok = opened.is_ok(),
            "pool: opened a connection"
        );
        match opened {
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

    // ANCHOR: close_free
    /// Closes every free connection, as after a wake from sleep, when their
    /// sockets may be dead without knowing it. Checked-out ones close on
    /// their next error.
    pub fn close_free(&self) {
        let mut state = self.shared.state();
        let closed = state.idle.len();
        state.idle.clear();
        state.open -= closed;
    }
    // ANCHOR_END: close_free

    /// How many connections this server may have now.
    #[must_use]
    pub fn max_connections(&self) -> usize {
        self.shared.state().limit
    }
}

/// Waits for a connection another task gives back, logging how long.
async fn timed_wait(
    purpose: &Purpose,
    receiver: oneshot::Receiver<Handoff>,
) -> Result<Handoff, oneshot::error::RecvError> {
    let started = Instant::now();
    let handoff = receiver.await;
    let ms = started.elapsed().as_millis();
    tracing::debug!(?purpose, ms, "pool: waited for a busy connection");
    handoff
}

/// Gives a connection back when its lease ends, or forgets a broken one.
pub(crate) fn release(shared: &Shared, id: u64, conn: Option<ImapConnection>) {
    let mut state = shared.state();
    state.busy.retain(|(busy, _)| *busy != id);
    match conn.filter(ImapConnection::is_usable) {
        Some(conn) => state.give_back(Idle {
            conn: Box::new(conn),
            since: Instant::now(),
        }),
        None => state.forget(),
    }
}

#[cfg(test)]
#[path = "pool_tests.rs"]
mod tests;
