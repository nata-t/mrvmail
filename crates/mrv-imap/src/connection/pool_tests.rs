use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::mailbox::Mailbox;
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AuthMethod, Security};

use crate::{
    Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool, Login, PoolLimits,
    PooledConn, Purpose,
};

/// Opens signed-in connections to a fake server and counts them.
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

async fn pool(limit: usize) -> (FakeServer, ImapPool, Arc<AtomicUsize>) {
    let options = FakeImap::default();
    for name in ["A", "B"] {
        options.daemon.lock().unwrap().create_mailbox(name).unwrap();
    }
    let server = options.start().await.unwrap();
    let opened = Arc::new(AtomicUsize::new(0));
    let connector = FakeConnector {
        addr: server.addr(),
        opened: Arc::clone(&opened),
    };
    let limits = PoolLimits {
        max_connections: limit,
        ..PoolLimits::default()
    };
    (server, ImapPool::new(connector, limits), opened)
}

fn mailbox(name: &str) -> Purpose {
    Purpose::Mailbox(name.to_owned())
}

async fn select(conn: &mut PooledConn, name: &str) {
    let mailbox = Mailbox::try_from(name.to_owned()).unwrap();
    conn.execute_ok(CommandBody::select(mailbox).unwrap())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_connection_already_in_the_mailbox_is_reused() {
    let (_server, pool, opened) = pool(5).await;
    let mut conn = pool.checkout(mailbox("A")).await.unwrap();
    select(&mut conn, "A").await;
    drop(conn);
    let again = pool.checkout(mailbox("A")).await.unwrap();
    assert_eq!(again.selected(), Some("A"));
    assert_eq!(opened.load(Ordering::SeqCst), 1);
}

// GetImapConnection: another mailbox gets its own connection while under
// the limit, so A stays selected.
#[tokio::test]
async fn another_mailbox_opens_a_new_connection_under_the_limit() {
    let (_server, pool, opened) = pool(5).await;
    let mut conn = pool.checkout(mailbox("A")).await.unwrap();
    select(&mut conn, "A").await;
    drop(conn);
    let other = pool.checkout(mailbox("B")).await.unwrap();
    assert_eq!(other.selected(), None);
    assert_eq!((opened.load(Ordering::SeqCst), pool.open_count()), (2, 2));
    drop(other);
    // Work that needs no mailbox takes a free connection instead.
    let _any = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!(opened.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn at_the_limit_a_free_connection_is_taken() {
    let (_server, pool, opened) = pool(1).await;
    let mut conn = pool.checkout(mailbox("A")).await.unwrap();
    select(&mut conn, "A").await;
    drop(conn);
    let other = pool.checkout(mailbox("B")).await.unwrap();
    assert_eq!(other.selected(), Some("A"));
    assert_eq!(opened.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn checkouts_wait_in_line_when_all_are_busy() {
    let (_server, pool, _opened) = pool(1).await;
    let held = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    let (first, second) = (pool.clone(), pool.clone());
    let first =
        tokio::spawn(async move { first.checkout(Purpose::AnyAuthenticated).await.map(drop) });
    tokio::time::sleep(Duration::from_millis(20)).await;
    let second =
        tokio::spawn(async move { second.checkout(Purpose::AnyAuthenticated).await.map(drop) });
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!first.is_finished() && !second.is_finished());
    drop(held);
    first.await.unwrap().unwrap();
    second.await.unwrap().unwrap();
    assert_eq!(pool.open_count(), 1);
}

// The INBOX connection stays for INBOX when more than one is allowed.
#[tokio::test]
async fn the_inbox_connection_is_kept_for_inbox() {
    let (_server, pool, _opened) = pool(2).await;
    let mut inbox = pool.checkout(mailbox("INBOX")).await.unwrap();
    select(&mut inbox, "INBOX").await;
    let busy = pool.checkout(mailbox("A")).await.unwrap();
    drop(inbox);
    let waiting = pool.clone();
    let wait = tokio::spawn(async move {
        waiting
            .checkout(mailbox("B"))
            .await
            .map(|c| c.selected().map(str::to_owned))
    });
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!wait.is_finished(), "B must not take the INBOX connection");
    let any = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!(any.selected(), Some("INBOX"));
    drop(busy);
    assert_eq!(wait.await.unwrap().unwrap(), None);
    drop(any);
}

#[tokio::test]
async fn a_broken_connection_is_not_given_back() {
    let (_server, pool, opened) = pool(1).await;
    let mut conn = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    conn.wire.close();
    drop(conn);
    assert_eq!(pool.open_count(), 0);
    let _fresh = pool.checkout(Purpose::AnyAuthenticated).await.unwrap();
    assert_eq!(opened.load(Ordering::SeqCst), 2);
}

// An idling lease (Phase 10) never makes work in its mailbox wait: that
// work opens another connection instead.
#[tokio::test]
async fn a_lease_held_for_push_does_not_block_its_mailbox() {
    let (_server, pool, opened) = pool(5).await;
    let mut idling = pool.checkout(mailbox("A")).await.unwrap();
    select(&mut idling, "A").await;
    idling.hold_for_push();
    let other = tokio::time::timeout(Duration::from_secs(2), pool.checkout(mailbox("A")))
        .await
        .expect("no wait for the idling connection")
        .unwrap();
    assert_eq!(other.selected(), None);
    assert_eq!(opened.load(Ordering::SeqCst), 2);
}

// After a wake (10.3.4) the free connections may be dead: they are closed,
// and the next checkout opens a fresh one.
#[tokio::test]
async fn close_free_drops_idle_connections() {
    let (_server, pool, opened) = pool(5).await;
    drop(pool.checkout(mailbox("A")).await.unwrap());
    assert_eq!(pool.open_count(), 1);
    pool.close_free();
    assert_eq!(pool.open_count(), 0);
    drop(pool.checkout(mailbox("A")).await.unwrap());
    assert_eq!(opened.load(Ordering::SeqCst), 2);
}
