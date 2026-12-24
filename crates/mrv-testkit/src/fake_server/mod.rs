//! What the fake IMAP and SMTP servers share: the listener, the TLS modes and
//! certificate, line I/O and the SASL exchange
//! (`mailnews/test/fakeserver/Maild.sys.mjs`, `Auth.sys.mjs`).

mod cert;
mod conn;
mod deflate_conn;
mod oauth2;
#[cfg(test)]
mod oauth2_tests;
mod sasl_exchange;
#[cfg(test)]
#[path = "client_tests.rs"]
pub(crate) mod test_client;

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

pub use cert::{DEFAULT_CERT_NAMES, FakeCert};
pub(crate) use conn::Conn;
pub use oauth2::OAuthLogins;
pub use sasl_exchange::Credentials;
pub(crate) use sasl_exchange::{SaslExchange, SaslStep};

/// How a fake server encrypts its connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TlsMode {
    /// Never.
    #[default]
    Plain,
    /// TLS from the first byte (IMAPS, SMTPS).
    Implicit,
    /// Plain, with `STARTTLS` offered until TLS is on.
    StartTls,
}

/// The commands a fake server received, for tests to check the order
/// (Thunderbird's `playTransaction`). Credentials are left out.
#[derive(Clone, Default)]
pub(crate) struct CommandLog(Arc<Mutex<Vec<String>>>);

impl CommandLog {
    pub(crate) fn push(&self, command: String) {
        if let Ok(mut log) = self.0.lock() {
            log.push(command);
        }
    }

    fn snapshot(&self) -> Vec<String> {
        self.0.lock().map_or_else(|_| Vec::new(), |log| log.clone())
    }
}

/// What a protocol handler gets for one connection.
pub(crate) struct Session {
    pub conn: Conn,
    pub acceptor: TlsAcceptor,
    pub mode: TlsMode,
    pub log: CommandLog,
    /// The user names clients tried to sign in as.
    pub users: CommandLog,
}

/// A connection that was just accepted, before any TLS handshake.
struct SessionStart {
    acceptor: TlsAcceptor,
    mode: TlsMode,
    log: CommandLog,
    users: CommandLog,
}

impl SessionStart {
    async fn open(self, stream: TcpStream) -> io::Result<Session> {
        let implicit = (self.mode == TlsMode::Implicit).then_some(&self.acceptor);
        let conn = Conn::open(stream, implicit).await?;
        Ok(Session {
            conn,
            acceptor: self.acceptor,
            mode: self.mode,
            log: self.log,
            users: self.users,
        })
    }
}

/// A running fake server on 127.0.0.1. Dropping it stops accepting.
pub struct FakeServer {
    addr: SocketAddr,
    cert: FakeCert,
    log: CommandLog,
    users: CommandLog,
    task: JoinHandle<()>,
}

impl FakeServer {
    /// The local address it listens on.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// The certificate it presents over TLS.
    #[must_use]
    pub fn cert(&self) -> &FakeCert {
        &self.cert
    }

    /// The commands received so far on all connections, in order, such as
    /// `CAPABILITY` or `AUTHENTICATE CRAM-MD5`.
    #[must_use]
    pub fn commands(&self) -> Vec<String> {
        self.log.snapshot()
    }

    /// The user names of every sign-in attempt so far, in order: one per
    /// `LOGIN`, and one per `AUTHENTICATE` / `AUTH` that got as far as
    /// sending a name. Passwords are never kept.
    #[must_use]
    pub fn usernames(&self) -> Vec<String> {
        self.users.snapshot()
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Binds 127.0.0.1:0 and runs `handler` for each connection.
pub(crate) async fn listen<H, F>(
    cert: FakeCert,
    mode: TlsMode,
    handler: H,
) -> io::Result<FakeServer>
where
    H: Fn(Session) -> F + Send + Sync + 'static,
    F: Future<Output = io::Result<()>> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let acceptor = cert.acceptor()?;
    let log = CommandLog::default();
    let users = CommandLog::default();
    let (task_log, task_users) = (log.clone(), users.clone());
    let handler = Arc::new(handler);
    let task = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let session = SessionStart {
                acceptor: acceptor.clone(),
                mode,
                log: task_log.clone(),
                users: task_users.clone(),
            };
            let handler = Arc::clone(&handler);
            tokio::spawn(async move {
                let session = session.open(stream).await?;
                handler(session).await
            });
        }
    });
    Ok(FakeServer {
        addr,
        cert,
        log,
        users,
        task,
    })
}
