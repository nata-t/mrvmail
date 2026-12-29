//! Push over IMAP (10.1): one pooled connection kept for IDLE in the
//! folder being watched, as Thunderbird keeps its Inbox connection idling
//! (`nsImapProtocol::Idle`). Each wait is one IDLE round, ended by `DONE`.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mrv_imap::{CapabilityFlags, DoneMode, IdleEvent, IdleSession, ImapConnection, PooledConn};
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::ImapBackend;
use super::messages::selected;
use crate::{BackendError, PushOutcome};

/// After the first change, more may follow; read them for this long
/// before `DONE`, so one sync covers a burst.
pub(crate) const BATCH: Duration = Duration::from_millis(250);

/// The connection kept for IDLE, and whether the server refused it.
#[derive(Default)]
pub(crate) struct IdleSlot {
    conn: Mutex<Option<PooledConn>>,
    refused: AtomicBool,
}

// ANCHOR: wait_for_changes
/// One IDLE round in `path`, at most `max_wait` long. `Unsupported` when
/// the server has no IDLE, refused it once, or allows a single connection
/// (the idling one would block every other command).
pub(crate) async fn wait_for_changes(
    backend: &ImapBackend,
    path: &str,
    max_wait: Duration,
) -> Result<PushOutcome, BackendError> {
    if backend.idle.refused.load(Ordering::Relaxed) || backend.pool.max_connections() < 2 {
        return Ok(PushOutcome::Unsupported);
    }
    let mut slot = backend.idle.conn.lock().await;
    let conn = match slot.take() {
        Some(conn)
            if conn
                .selected()
                .is_some_and(|s| s.eq_ignore_ascii_case(path)) =>
        {
            conn
        }
        _ => selected(backend, path).await?,
    };
    if !conn.capabilities().has(CapabilityFlags::IDLE) {
        return Ok(PushOutcome::Unsupported);
    }
    // Syncs and body fetches in this folder use other connections.
    conn.hold_for_push();
    // Dropped mid-IDLE (the loop was cancelled), the connection is closed
    // rather than handed back still idling.
    let mut lease = Lease(Some(conn));
    match idle_round(lease.conn(), max_wait).await {
        Ok(outcome) => {
            *slot = lease.0.take();
            Ok(outcome)
        }
        Err(mrv_imap::ImapError::IdleRejected { text }) => {
            tracing::info!(%text, "the server refused IDLE; polling instead");
            backend.idle.refused.store(true, Ordering::Relaxed);
            lease.give_back();
            Ok(PushOutcome::Unsupported)
        }
        Err(error) => Err(error.into()),
    }
}
// ANCHOR_END: wait_for_changes

// ANCHOR: idle_round
/// IDLE until a change or `max_wait`, then up to [`BATCH`] more, then
/// `DONE`. A change reported after `DONE` still counts (RFC 2177 §3).
async fn idle_round(
    conn: &mut ImapConnection,
    max_wait: Duration,
) -> Result<PushOutcome, mrv_imap::ImapError> {
    let mut session = IdleSession::start(conn).await?;
    let changed = changed_before(&mut session, Instant::now() + max_wait).await?;
    if changed {
        changed_before(&mut session, Instant::now() + BATCH).await?;
    }
    let after = session.done(DoneMode::Normal).await?;
    if changed || after.iter().any(is_change) {
        return Ok(PushOutcome::Changed);
    }
    Ok(PushOutcome::Timeout)
}
// ANCHOR_END: idle_round

/// Whether a change came before `deadline`; returns at the first one.
async fn changed_before(
    session: &mut IdleSession<'_>,
    deadline: Instant,
) -> Result<bool, mrv_imap::ImapError> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(false);
        }
        match session.next_event(left).await? {
            None => return Ok(false),
            Some(event) if is_change(&event) => return Ok(true),
            Some(_) => {}
        }
    }
}

fn is_change(event: &IdleEvent) -> bool {
    matches!(
        event,
        IdleEvent::Exists(_) | IdleEvent::Expunge(_) | IdleEvent::Vanished(_) | IdleEvent::Fetch(_)
    )
}

/// A connection that is closed when dropped unless given back.
struct Lease(Option<PooledConn>);

impl Lease {
    fn conn(&mut self) -> &mut ImapConnection {
        self.0
            .as_deref_mut()
            .unwrap_or_else(|| unreachable!("a lease holds its connection until it ends"))
    }

    /// Back to the pool: the connection is out of IDLE.
    fn give_back(&mut self) {
        drop(self.0.take());
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(conn) = self.0.take() {
            conn.discard();
        }
    }
}

#[cfg(test)]
#[path = "push_tests.rs"]
mod tests;
