//! Opening an account's IMAP connections for the pool: connect, sign in
//! with the stored password or token, run the session setup, and remember
//! what it learned.
use std::sync::Arc;

use mrv_accounts::{ImapLogin, Secret, TokenManager};
use mrv_imap::{
    AccountImapSettings, Connector, Credential, Endpoint, ImapConnection, ImapError, Login,
};
use mrv_net::{Dialer, TlsPolicy};
use mrv_types::AuthMethod;

use super::{OAuthTokens, SessionFacts};

/// What the login proves itself with.
pub enum LoginSecret {
    Password(Secret),
    OAuth(OAuthTokens),
}

impl From<mrv_accounts::Credential> for LoginSecret {
    fn from(credential: mrv_accounts::Credential) -> Self {
        match credential {
            mrv_accounts::Credential::Password(secret) => Self::Password(secret),
            mrv_accounts::Credential::OAuth(manager) => Self::OAuth(OAuthTokens(manager)),
        }
    }
}

/// The [`Connector`] of one account's server.
pub struct AccountConnector<D: Dialer> {
    dialer: D,
    endpoint: Endpoint,
    username: String,
    auth: AuthMethod,
    secret: LoginSecret,
    tls: TlsPolicy,
    settings: AccountImapSettings,
    facts: SessionFacts,
}

impl<D: Dialer> AccountConnector<D> {
    /// From the account's stored login (`AccountService::imap_login`).
    #[must_use]
    pub fn new(login: ImapLogin, dialer: D, settings: AccountImapSettings) -> Self {
        let server = login.server;
        Self {
            dialer,
            endpoint: Endpoint::new(&server.host, server.port, server.security),
            username: server.username.unwrap_or_default(),
            auth: server.auth,
            secret: login.credential.into(),
            tls: login.tls,
            settings,
            facts: SessionFacts::new(),
        }
    }

    /// The listing plan this connector records on each open; share it with
    /// the backend.
    #[must_use]
    pub fn facts(&self) -> SessionFacts {
        self.facts.clone()
    }

    /// The token manager, for the refresher an `OAuth2` account runs.
    #[must_use]
    pub fn token_manager(&self) -> Option<Arc<TokenManager>> {
        match &self.secret {
            LoginSecret::OAuth(tokens) => Some(Arc::clone(&tokens.0)),
            LoginSecret::Password(_) => None,
        }
    }
}

#[async_trait::async_trait]
impl<D: Dialer + 'static> Connector for AccountConnector<D> {
    // ANCHOR: account_connector_open
    async fn open(&self) -> Result<ImapConnection, ImapError> {
        let started = std::time::Instant::now();
        let mut conn = ImapConnection::connect(&self.dialer, &self.endpoint, self.tls).await?;
        let connected = started.elapsed().as_millis();
        let credential = match &self.secret {
            LoginSecret::Password(secret) => Credential::Password(secret.expose()),
            LoginSecret::OAuth(tokens) => Credential::OAuth(tokens),
        };
        let login = Login {
            username: &self.username,
            auth: self.auth,
            credential,
        };
        conn.authenticate(&login).await?;
        let signed_in = started.elapsed().as_millis();
        let info = conn.after_authenticated(&self.settings).await?;
        let ms = started.elapsed().as_millis();
        tracing::debug!(connected, signed_in, ms, "imap: opened a session");
        let delimiter = match info.namespaces {
            Some(_) => None,
            None => conn.hierarchy_delimiter().await?,
        };
        self.facts.record(&info, delimiter);
        Ok(conn)
    }
    // ANCHOR_END: account_connector_open
}
