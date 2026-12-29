//! A connection on lease from the pool; it goes back when dropped.
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use super::connect::ImapConnection;
use super::pool::{Shared, release};

pub struct PooledConn {
    conn: Option<ImapConnection>,
    pool: Arc<Shared>,
    id: u64,
}

impl PooledConn {
    pub(crate) fn new(conn: ImapConnection, pool: Arc<Shared>, id: u64) -> Self {
        Self {
            conn: Some(conn),
            pool,
            id,
        }
    }

    // ANCHOR: hold_for_push
    /// Marks this lease as long-lived, as the IDLE connection is (Phase
    /// 10): work in its mailbox takes or opens another connection instead
    /// of waiting for this one, which may not come back for 29 minutes.
    pub fn hold_for_push(&self) {
        let mut state = self.pool.state();
        if let Some(entry) = state.busy.iter_mut().find(|(id, _)| *id == self.id) {
            entry.1 = None;
        }
    }
    // ANCHOR_END: hold_for_push

    /// Closes the connection instead of giving it back.
    pub fn discard(mut self) {
        self.conn = None;
    }
}

impl Deref for PooledConn {
    type Target = ImapConnection;

    fn deref(&self) -> &ImapConnection {
        // Only `drop` takes the connection out.
        self.conn
            .as_ref()
            .unwrap_or_else(|| unreachable!("a lease always holds its connection"))
    }
}

impl DerefMut for PooledConn {
    fn deref_mut(&mut self) -> &mut ImapConnection {
        self.conn
            .as_mut()
            .unwrap_or_else(|| unreachable!("a lease always holds its connection"))
    }
}

impl Drop for PooledConn {
    fn drop(&mut self) {
        release(&self.pool, self.id, self.conn.take());
    }
}
