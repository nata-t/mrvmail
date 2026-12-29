//! The `folder_refresh` scenario (Phase 8's done criteria): a whole folder
//! refresh, LIST through counts, timed against the fake server with many
//! folders and against the local Dovecot of `just integration-up`.
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use anyhow::Context;
use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_net::{TcpDialer, TlsError, TlsPolicy};
use mrv_store::{AccountKind, NewAccount, Store, insert_account};
use mrv_sync::{FolderRules, ImapBackend, NoSyncEvents, SessionFacts, refresh_folders};
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AccountId, AuthMethod, Security};

/// The Dovecot of `compose.integration.yml`, seeded by `seed-bench-folders.sh`.
pub const DOVECOT: (&str, u16) = ("127.0.0.1", 10993);
const DOVECOT_USER: &str = "alice@mrv.test";
const DOVECOT_PASSWORD: &str = "alice-local-test-password";

/// One timed refresh: how many folders the server listed and how long the
/// first refresh (every folder new) and the second (nothing changed) took.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefreshTiming {
    pub folders: usize,
    pub first_ms: f64,
    pub again_ms: f64,
}

/// Signs in with a password and records the session facts, as the account
/// connector (8.6.5) does.
pub(crate) struct PasswordConnector {
    endpoint: Endpoint,
    tls: TlsPolicy,
    username: &'static str,
    password: &'static str,
    pub(crate) facts: SessionFacts,
}

#[async_trait::async_trait]
impl Connector for PasswordConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let mut conn = ImapConnection::connect(&TcpDialer, &self.endpoint, self.tls).await?;
        let login = Login {
            username: self.username,
            auth: AuthMethod::Password,
            credential: Credential::Password(self.password),
        };
        conn.authenticate(&login).await?;
        let info = conn
            .after_authenticated(&AccountImapSettings::default())
            .await?;
        let delimiter = match info.namespaces {
            Some(_) => None,
            None => conn.hierarchy_delimiter().await?,
        };
        self.facts.record(&info, delimiter);
        Ok(conn)
    }
}

/// A store in `dir` with one IMAP account.
async fn store_with_account(dir: &Path) -> anyhow::Result<(Arc<Store>, AccountId)> {
    let store = Arc::new(Store::open(&dir.join("db.sqlite"), "bench")?);
    let account = NewAccount {
        kind: AccountKind::Imap,
        display_name: "bench",
        email: None,
        created_at: 0,
    };
    let id = store
        .writer()
        .write(move |tx| insert_account(tx, &account))
        .await?;
    Ok((store, id))
}

// ANCHOR: timed_refresh
/// Two refreshes through a fresh pool and store: the first inserts every
/// folder, the second finds nothing to change.
async fn timed_refresh(connector: PasswordConnector) -> anyhow::Result<RefreshTiming> {
    let facts = connector.facts.clone();
    let pool = ImapPool::new(connector, PoolLimits::default());
    let backend = ImapBackend::new(pool, facts, FolderRules::default());
    let dir = tempfile::tempdir()?;
    let (store, account) = store_with_account(dir.path()).await?;
    let start = Instant::now();
    let report = refresh_folders(&backend, &store, account, &NoSyncEvents).await?;
    let first_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    refresh_folders(&backend, &store, account, &NoSyncEvents).await?;
    Ok(RefreshTiming {
        folders: report.listed,
        first_ms,
        again_ms: start.elapsed().as_secs_f64() * 1000.0,
    })
}
// ANCHOR_END: timed_refresh

/// A refresh against the fake server holding `folders` subscribed folders
/// besides INBOX. Budget: 500 folders in under 1 s.
///
/// # Errors
///
/// If the server can't start or the refresh fails.
pub async fn refresh_fake(folders: usize) -> anyhow::Result<RefreshTiming> {
    let options = FakeImap::default();
    {
        let mut daemon = options
            .daemon
            .lock()
            .map_err(|_| anyhow::anyhow!("the fake server's model is poisoned"))?;
        for n in 0..folders {
            daemon
                .create_mailbox(&format!("bench-{n:04}"))
                .map_err(|e| anyhow::anyhow!("creating bench-{n:04}: {e:?}"))?
                .subscribed = true;
        }
    }
    let server = options.start().await?;
    let connector = plain_connector(server.addr());
    timed_refresh(connector).await
}

/// The fake server's only user, over plain TCP.
pub(crate) fn plain_connector(addr: SocketAddr) -> PasswordConnector {
    PasswordConnector {
        endpoint: Endpoint::new(&addr.ip().to_string(), addr.port(), Security::None),
        tls: TlsPolicy::Verify,
        username: "user",
        password: "password",
        facts: SessionFacts::new(),
    }
}

/// The local Dovecot's `alice`, pinning its self-signed certificate the way
/// a user who trusted it would.
///
/// # Errors
///
/// If Dovecot isn't up (`just dovecot-up`).
pub(crate) async fn dovecot_connector() -> anyhow::Result<PasswordConnector> {
    let endpoint = Endpoint::new(DOVECOT.0, DOVECOT.1, Security::Tls);
    let refused = ImapConnection::connect(&TcpDialer, &endpoint, TlsPolicy::Verify)
        .await
        .err()
        .context("Dovecot's self-signed certificate was accepted unpinned")?;
    let ImapError::Tls(TlsError::Cert(problem)) = refused else {
        anyhow::bail!(
            "Dovecot isn't reachable on {}:{}: {refused}",
            DOVECOT.0,
            DOVECOT.1
        );
    };
    Ok(PasswordConnector {
        endpoint,
        tls: TlsPolicy::Pinned {
            sha256: problem.sha256,
        },
        username: DOVECOT_USER,
        password: DOVECOT_PASSWORD,
        facts: SessionFacts::new(),
    })
}

/// A refresh against the local Dovecot. Budget: 100 folders in under 500 ms.
///
/// # Errors
///
/// If Dovecot isn't up (`just integration-up`) or the refresh fails.
pub async fn refresh_dovecot() -> anyhow::Result<RefreshTiming> {
    timed_refresh(dovecot_connector().await?).await
}
