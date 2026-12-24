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
