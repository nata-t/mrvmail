use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use imap_next::imap_types::command::Command;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::extensions::ImapExtension;
use mrv_testkit::fake_imap::{FakeImap, Flow, SessionCtx};
use mrv_types::{AuthMethod, Security};

use super::PoolLimits;
use crate::{Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool, Login, Purpose};

// GetMaximumConnectionsNumber: 0 or unset → 5, negative → 1.
#[test]
fn the_setting_maps_like_max_cached_connections() {
    let max = |setting, gmail| PoolLimits::from_setting(setting, gmail).max_connections;
    assert_eq!(
        [
            max(None, false),
            max(Some(0), false),
            max(Some(-3), false),
            max(Some(2), false)
        ],
        [5, 5, 1, 2]
    );
    assert_eq!([max(None, true), max(Some(3), true)], [10, 3]);
    assert_eq!(PoolLimits::default().idle_drop, Duration::from_mins(29));
}

struct FakeConnector {
    addr: SocketAddr,
    opened: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl Connector for FakeConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        let dialer = MapDialer::new().route("localhost", 143, self.addr);
        let endpoint = Endpoint::new("localhost", 143, Security::None);
        let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify).await?;
        let login = Login {
            username: "user",
            auth: AuthMethod::Password,
            credential: Credential::Password("password"),
        };
        conn.authenticate(&login).await?;
        Ok(conn)
    }
}

/// Answers NOOP with BAD, like a server that lost the session.
struct BadNoop;

#[async_trait::async_trait]
impl ImapExtension for BadNoop {
    fn capabilities(&self) -> Vec<String> {
        Vec::new()
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        if command.body.name() != "NOOP" {
            return Ok(None);
        }
        ctx.tagged(command.tag.as_ref(), "BAD session lost").await?;
        Ok(Some(Flow::Continue))
    }
}

async fn pool(options: FakeImap) -> (FakeServer, ImapPool, Arc<AtomicUsize>) {
    let server = options.start().await.unwrap();
    let opened = Arc::new(AtomicUsize::new(0));
    let connector = FakeConnector {
        addr: server.addr(),
        opened: Arc::clone(&opened),
    };
    (
        server,
        ImapPool::new(connector, PoolLimits::default()),
        opened,
    )
}

/// Lets a free connection sit for `idle` on a paused clock. The clock runs
/// again before more I/O: a paused clock jumps ahead while sockets wait.
async fn sit(pool: &ImapPool, idle: Duration) {
    drop(pool.checkout(Purpose::AnyAuthenticated).await.unwrap());
    tokio::time::pause();
    tokio::time::advance(idle).await;
    tokio::time::resume();
}

#[tokio::test]
async fn a_connection_free_for_29_minutes_is_closed() {
    let (_server, pool, opened) = pool(FakeImap::default()).await;
    sit(&pool, Duration::from_mins(29)).await;
    let _conn = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!((opened.load(Ordering::SeqCst), pool.open_count()), (2, 1));
}

#[tokio::test]
async fn a_connection_free_for_over_5_minutes_gets_a_noop_first() {
    let (server, pool, opened) = pool(FakeImap::default()).await;
    sit(&pool, Duration::from_mins(6)).await;
    let _conn = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!(server.commands().last().map(String::as_str), Some("NOOP"));
    assert_eq!(opened.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_connection_that_fails_its_noop_is_replaced() {
    let (_server, pool, opened) = pool(FakeImap::default().extension(BadNoop)).await;
    sit(&pool, Duration::from_mins(6)).await;
    let _conn = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!((opened.load(Ordering::SeqCst), pool.open_count()), (2, 1));
}
