//! Push over IMAP (10.1): one pooled connection kept for IDLE in the
//! folder being watched, as Thunderbird keeps its Inbox connection idling
//! (`nsImapProtocol::Idle`). Each wait is one IDLE round, ended by `DONE`;
//! with NOTIFY (10.2.5) the round also hears about other folders.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mrv_imap::{CapabilityFlags, DoneMode, IdleEvent, IdleSession, ImapConnection, PooledConn};
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::ImapBackend;
use super::messages::selected;
use super::push_notify::{NotifyMode, ensure_notify};
use crate::push::{NotifyHints, ends_wait, notify_hints};
use crate::{BackendError, PushOutcome};

/// After the first change, more may follow; read them for this long
/// before `DONE`, so one sync covers a burst.
pub(crate) const BATCH: Duration = Duration::from_millis(250);

/// The connection kept for IDLE, and whether the server refused it.
#[derive(Default)]
pub(crate) struct IdleSlot {
    held: Mutex<Option<Held>>,
    refused: AtomicBool,
    /// NOTIFY is on for the held connection: other folders need no poll.
    covers: AtomicBool,
}

/// The idling connection between rounds, with its NOTIFY state.
struct Held {
    conn: PooledConn,
    notify: NotifyMode,
}

impl IdleSlot {
    pub(crate) fn covers_other_folders(&self) -> bool {
        self.covers.load(Ordering::Relaxed)
    }

    /// Drops the connection kept between rounds. A round in progress
    /// holds the lock and closes its own connection when cancelled.
    pub(crate) fn forget_held(&self) {
        if let Ok(mut held) = self.held.try_lock()
            && let Some(held) = held.take()
        {
            held.conn.discard();
        }
        self.covers.store(false, Ordering::Relaxed);
    }
}

// ANCHOR: wait_for_changes
/// One IDLE round in `path`, at most `max_wait` long, with NOTIFY on when
/// the server has it. `Unsupported` when the server has no IDLE, refused it
/// once, or allows a single connection (the idling one would block every
/// other command).
pub(crate) async fn wait_for_changes(
    backend: &ImapBackend,
    path: &str,
    max_wait: Duration,
) -> Result<PushOutcome, BackendError> {
    if backend.idle.refused.load(Ordering::Relaxed) || backend.pool.max_connections() < 2 {
        return Ok(PushOutcome::Unsupported);
    }
    let mut slot = backend.idle.held.lock().await;
    let (conn, notify) = take_or_select(backend, slot.take(), path).await?;
    if !conn.capabilities().has(CapabilityFlags::IDLE) {
        return Ok(PushOutcome::Unsupported);
    }
    // Syncs and body fetches in this folder use other connections.
    conn.hold_for_push();
    // Dropped mid-IDLE (the loop was cancelled), the connection is closed
    // rather than handed back still idling.
    let mut lease = Lease(Some(conn));
    let covers = &backend.idle.covers;
    match idle_round(lease.conn(), notify, max_wait, covers).await {
        Ok((events, notify)) => {
            let hints = notify_hints(&events, path);
            let notify = if hints.overflow {
                NotifyMode::Off
            } else {
                notify
            };
            backend
                .idle
                .covers
                .store(notify == NotifyMode::On, Ordering::Relaxed);
            *slot = lease.0.take().map(|conn| Held { conn, notify });
            Ok(outcome(hints, path))
        }
        Err(mrv_imap::ImapError::IdleRejected { text }) => {
            covers.store(false, Ordering::Relaxed);
            tracing::info!(%text, "the server refused IDLE; polling instead");
            backend.idle.refused.store(true, Ordering::Relaxed);
            lease.give_back();
            Ok(PushOutcome::Unsupported)
        }
        Err(error) => {
            covers.store(false, Ordering::Relaxed);
            Err(error.into())
        }
    }
}
// ANCHOR_END: wait_for_changes

/// The held connection when it is still in `path`, else a new one there,
/// with NOTIFY not tried yet.
async fn take_or_select(
    backend: &ImapBackend,
    held: Option<Held>,
    path: &str,
) -> Result<(PooledConn, NotifyMode), BackendError> {
    match held {
        Some(held) if is_in(&held.conn, path) => Ok((held.conn, held.notify)),
        _ => Ok((selected(backend, path).await?, NotifyMode::Unset)),
    }
}

fn is_in(conn: &PooledConn, path: &str) -> bool {
    conn.selected()
        .is_some_and(|s| s.eq_ignore_ascii_case(path))
}

fn outcome(hints: NotifyHints, path: &str) -> PushOutcome {
    if hints.watched || !hints.elsewhere.is_empty() {
        let (watched, elsewhere) = (hints.watched, &hints.elsewhere);
        tracing::info!(
            path,
            watched,
            ?elsewhere,
            "IDLE: the server reported changes"
        );
        let NotifyHints {
            watched, elsewhere, ..
        } = hints;
        return PushOutcome::Changed { watched, elsewhere };
    }
    PushOutcome::Timeout
}

// ANCHOR: idle_round
/// NOTIFY if not tried yet (and `covers` says whether it is on), then IDLE
/// until an event or `max_wait`, up to
/// [`BATCH`] more, then `DONE`. Returns every event of the round, those
/// after `DONE` too (RFC 2177 §3). A change already in the NOTIFY reply
/// (mail that came after the last sync) ends the round without IDLE.
async fn idle_round(
    conn: &mut ImapConnection,
    notify: NotifyMode,
    max_wait: Duration,
    covers: &AtomicBool,
) -> Result<(Vec<IdleEvent>, NotifyMode), mrv_imap::ImapError> {
    let (notify, mut events) = ensure_notify(conn, notify).await?;
    covers.store(notify == NotifyMode::On, Ordering::Relaxed);
    if events.iter().any(ends_wait) {
        return Ok((events, notify));
    }
    let mut session = IdleSession::start(conn).await?;
    if read_until(&mut session, Instant::now() + max_wait, &mut events).await? {
        read_until(&mut session, Instant::now() + BATCH, &mut events).await?;
    }
    events.extend(session.done(DoneMode::Normal).await?);
    Ok((events, notify))
}
// ANCHOR_END: idle_round

/// Gathers events until one that matters or `deadline`; `true` if one came.
async fn read_until(
    session: &mut IdleSession<'_>,
    deadline: Instant,
    events: &mut Vec<IdleEvent>,
) -> Result<bool, mrv_imap::ImapError> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(false);
        }
        let Some(event) = session.next_event(left).await? else {
            return Ok(false);
        };
        let matters = ends_wait(&event);
        events.push(event);
        if matters {
            return Ok(true);
        }
    }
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
