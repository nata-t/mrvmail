//! The real thing (`just smoke-live`, never in CI): with a Google client ID
//! and `MRV_SMOKE_GOOGLE_EMAIL` in `.env.local`, the browser sign-in (the
//! user clicks Allow), then the account's folder list and the newest 500
//! Inbox headers through the same backend the app uses. Gmail's own
//! handling (labels, `X-GM-*`) is Phase 19; this only proves the sync
//! paths still work there. Prints only pass or skip lines; tokens never
//! leave memory.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use futures_util::StreamExt as _;
use mrv_accounts::{
    BrowserOpener, ClientIds, Endpoints, FlowRequest, GOOGLE, GrantKey, MemoryStore, OAuthFlow,
    TokenManager, TokenStore,
};
use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, ImapPool,
    Login, PoolLimits,
};
use mrv_net::{HttpClient, TcpDialer, TlsPolicy, Url};
use mrv_store::{AccountKind, NewAccount, Store, insert_account};
use mrv_sync::{
    FolderRules, ImapBackend, MailBackend, NoSyncEvents, OAuthTokens, SessionFacts, refresh_folders,
};
use mrv_types::{AccountId, AuthMethod, CancelToken, Security, SelectMode, UidSet};

const EMAIL_VAR: &str = "MRV_SMOKE_GOOGLE_EMAIL";
const GMAIL_IMAP: (&str, u16) = ("imap.gmail.com", 993);
/// Headers fetched from the top of the Inbox.
const NEWEST: u32 = 500;

/// Opens the user's default browser.
struct XdgOpen;

impl BrowserOpener for XdgOpen {
    fn open(&self, url: &Url) -> Result<(), String> {
        std::process::Command::new("xdg-open")
            .arg(url.as_str())
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

/// Signs in to Gmail with the token manager's access token.
struct GmailConnector {
    email: String,
    tokens: OAuthTokens,
    facts: SessionFacts,
}

#[async_trait::async_trait]
impl Connector for GmailConnector {
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let endpoint = Endpoint::new(GMAIL_IMAP.0, GMAIL_IMAP.1, Security::Tls);
        let mut conn = ImapConnection::connect(&TcpDialer, &endpoint, TlsPolicy::Verify).await?;
        let login = Login {
            username: &self.email,
            auth: AuthMethod::OAuth2,
            credential: Credential::OAuth(&self.tokens),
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

fn env_local() -> HashMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.local");
    dotenvy::from_path_iter(path).map_or_default(|vars| vars.filter_map(Result::ok).collect())
}

/// The browser sign-in, then a token manager holding the grant in memory.
async fn sign_in(email: &str, ids: &ClientIds) -> Arc<TokenManager> {
    let request = FlowRequest {
        endpoints: Endpoints::from(&GOOGLE),
        client: ids.get(GOOGLE.client).unwrap().clone(),
        scope: GOOGLE.all_scopes(),
        login_hint: Some(email.to_owned()),
    };
    let http = HttpClient::new().unwrap();
    println!("google: opening the browser; sign in as {email} and click Allow");
    let tokens = OAuthFlow::new(http.clone())
        .run(&request, &XdgOpen, &CancelToken::new())
        .await
        .expect("browser sign-in");
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Store::open(&dir.path().join("tokens.sqlite"), "smoke").unwrap());
    let store = TokenStore::new(db, Arc::new(MemoryStore::new()));
    let key = GrantKey {
        account: AccountId(1),
        issuer: GOOGLE.id.into(),
        username: email.into(),
    };
    let manager = Arc::new(TokenManager::new(key, request, http, store));
    manager.adopt(tokens).await.unwrap();
    manager
}

/// A fresh store with one IMAP account for the folder list.
async fn store_with_account(dir: &Path, email: &str) -> (Arc<Store>, AccountId) {
    let store = Arc::new(Store::open(&dir.join("db.sqlite"), "smoke").unwrap());
    let email = email.to_owned();
    let id = store
        .writer()
        .write(move |tx| {
            let account = NewAccount {
                kind: AccountKind::Imap,
                display_name: "smoke",
                email: Some(&email),
                created_at: 0,
            };
            insert_account(tx, &account)
        })
        .await
        .unwrap();
    (store, id)
}

// ANCHOR: smoke_live_sync
/// The folder list, then the newest [`NEWEST`] Inbox headers.
async fn smoke(email: &str, manager: Arc<TokenManager>) {
    let connector = GmailConnector {
        email: email.to_owned(),
        tokens: OAuthTokens(manager),
        facts: SessionFacts::new(),
    };
    let facts = connector.facts.clone();
    let pool = ImapPool::new(connector, PoolLimits::default());
    let backend = ImapBackend::new(pool, facts, FolderRules::default());
    let dir = tempfile::tempdir().unwrap();
    let (store, account) = store_with_account(dir.path(), email).await;
    let report = refresh_folders(&backend, &store, account, &NoSyncEvents)
        .await
        .expect("folder list");
    assert!(report.listed > 0, "Gmail listed no folders");
    println!("google: {} folders listed", report.listed);

    let selected = backend
        .select("INBOX", SelectMode::Plain)
        .await
        .expect("SELECT INBOX");
    // UIDNEXT is optional in the reply (RFC 3501 §6.3.1); EXISTS bounds the UIDs.
    let uid_next = selected.uid_next.unwrap_or(selected.exists + 1);
    let high = uid_next.saturating_sub(1);
    let low = uid_next.saturating_sub(NEWEST).max(1);
    let mut stream = backend
        .fetch_headers("INBOX", &UidSet::range(low, high))
        .await
        .expect("UID FETCH");
    let mut fetched = 0u32;
    while let Some(header) = stream.next().await {
        let header = header.expect("a header");
        assert!(
            header.envelope.is_some(),
            "UID {} came without ENVELOPE",
            header.uid
        );
        fetched += 1;
    }
    assert!(fetched > 0, "no headers in {low}:{high}");
    println!("google: {fetched} of the newest Inbox headers fetched ({low}:{high})");
}
// ANCHOR_END: smoke_live_sync

#[tokio::test]
#[ignore = "signs in to a real account; run with `just smoke-live`"]
async fn smoke_live_sync() {
    let vars = env_local();
    let ids = ClientIds::load();
    let email = vars
        .get(EMAIL_VAR)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
    let Some(email) = email.filter(|_| ids.is_configured(GOOGLE.client)) else {
        println!("google: skipped (no client ID or no {EMAIL_VAR} in .env.local)");
        return;
    };
    let manager = sign_in(&email, &ids).await;
    smoke(&email, manager).await;
}
