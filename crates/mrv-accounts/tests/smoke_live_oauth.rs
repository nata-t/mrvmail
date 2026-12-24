//! The real thing (`just smoke-live`, never in CI): for each provider with a
//! client ID and an `MRV_SMOKE_*_EMAIL` in `.env.local`, the browser sign-in
//! (the user clicks Allow), IMAP and SMTP logins with the token, then a
//! forced refresh and both logins again. Prints only pass or skip lines;
//! tokens never leave memory.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use mrv_accounts::{
    BrowserOpener, ClientIds, Credential, Endpoints, FlowRequest, GOOGLE, GrantKey, IssuerDetails,
    MICROSOFT, MemoryStore, OAuthFlow, ServerConfig, TokenManager, TokenStore, verify_login,
};
use mrv_net::{HttpClient, TcpDialer, TlsPolicy, Url};
use mrv_store::Store;
use mrv_types::{AccountId, AuthMethod, CancelToken, Protocol, Security, ServerRole};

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

struct Provider {
    issuer: &'static IssuerDetails,
    email_var: &'static str,
    imap: (&'static str, u16),
    smtp: (&'static str, u16),
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        issuer: &GOOGLE,
        email_var: "MRV_SMOKE_GOOGLE_EMAIL",
        imap: ("imap.gmail.com", 993),
        smtp: ("smtp.gmail.com", 465),
    },
    Provider {
        issuer: &MICROSOFT,
        email_var: "MRV_SMOKE_MS_EMAIL",
        imap: ("outlook.office365.com", 993),
        smtp: ("smtp.office365.com", 587),
    },
];

fn env_local() -> HashMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.local");
    dotenvy::from_path_iter(path).map_or_default(|vars| vars.filter_map(Result::ok).collect())
}

fn server(protocol: Protocol, (host, port): (&str, u16), email: &str) -> ServerConfig {
    let security = if port == 587 {
        Security::StartTls
    } else {
        Security::Tls
    };
    ServerConfig {
        protocol,
        host: host.into(),
        port,
        security,
        auth: AuthMethod::OAuth2,
        auth_alternatives: vec![],
        username: email.into(),
    }
}

async fn both_logins(provider: &Provider, email: &str, credential: &Credential) {
    let imap = server(Protocol::Imap, provider.imap, email);
    let smtp = server(Protocol::Smtp, provider.smtp, email);
    verify_login(
        &TcpDialer,
        (ServerRole::Incoming, &imap),
        credential,
        TlsPolicy::Verify,
    )
    .await
    .expect("IMAP login");
    verify_login(
        &TcpDialer,
        (ServerRole::Outgoing, &smtp),
        credential,
        TlsPolicy::Verify,
    )
    .await
    .expect("SMTP login");
}

async fn smoke(provider: &Provider, email: &str, ids: &ClientIds) {
    let name = provider.issuer.id;
    let request = FlowRequest {
        endpoints: Endpoints::from(provider.issuer),
        client: ids.get(provider.issuer.client).unwrap().clone(),
        scope: provider.issuer.all_scopes(),
        login_hint: Some(email.to_owned()),
    };
    let http = HttpClient::new().unwrap();
    println!("{name}: opening the browser; sign in as {email} and click Allow");
    let tokens = OAuthFlow::new(http.clone())
        .run(&request, &XdgOpen, &CancelToken::new())
        .await
        .expect("browser sign-in");
    assert!(
        tokens.refresh_token.is_some(),
        "{name} gave no refresh token"
    );
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Store::open(&dir.path().join("db.sqlite"), "smoke").unwrap());
    let store = TokenStore::new(db, Arc::new(MemoryStore::new()));
    let key = GrantKey {
        account: AccountId(1),
        issuer: name.into(),
        username: email.into(),
    };
    let manager = Arc::new(TokenManager::new(key, request, http, store));
    manager.adopt(tokens).await.unwrap();
    let credential = Credential::OAuth(Arc::clone(&manager));
    both_logins(provider, email, &credential).await;
    println!("{name}: IMAP and SMTP accepted the token");
    manager.refresh().await.expect("forced refresh");
    both_logins(provider, email, &credential).await;
    println!("{name}: a refreshed token works too");
}

#[tokio::test]
#[ignore = "signs in to real accounts; run with `just smoke-live`"]
async fn smoke_live_oauth() {
    let vars = env_local();
    let ids = ClientIds::load();
    let mut ran = 0;
    for provider in &PROVIDERS {
        let name = provider.issuer.id;
        let email = vars
            .get(provider.email_var)
            .filter(|v| !v.trim().is_empty());
        let Some(email) = email.filter(|_| ids.is_configured(provider.issuer.client)) else {
            println!(
                "{name}: skipped (no client ID or no {} in .env.local)",
                provider.email_var
            );
            continue;
        };
        smoke(provider, email.trim(), &ids).await;
        ran += 1;
    }
    assert!(ran > 0, "no provider was configured");
}
