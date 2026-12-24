//! What the account service needs for `OAuth2` accounts: the app's client
//! registrations, an HTTP client for token requests, and one token manager
//! per account, made on first use (`OAuth2Module.initFromHostname`).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mrv_net::HttpClient;
use mrv_store::ServerRow;
use mrv_types::{AccountId, Protocol};

use super::AccountService;
use crate::oauth::{
    BrowserOpener, Endpoints, FlowRequest, GrantKey, OAuthError, OAuthFlow, TokenManager,
    TokenStore, host_details,
};
use crate::{AccountsError, ClientIds};

/// Shared by every clone of the service.
pub struct OAuthContext {
    client_ids: ClientIds,
    http: HttpClient,
    /// One flow for the whole app, so its one-per-issuer gate and cooldown
    /// cover setup and "Sign in again" alike.
    pub(crate) flow: OAuthFlow,
    pub(crate) browser: Option<Arc<dyn BrowserOpener>>,
    /// Endpoints that replace an issuer's real ones, for tests.
    overrides: HashMap<&'static str, Endpoints>,
    managers: Mutex<HashMap<AccountId, Arc<TokenManager>>>,
}

impl OAuthContext {
    #[must_use]
    pub fn new(client_ids: ClientIds, http: HttpClient) -> Self {
        Self {
            flow: OAuthFlow::new(http.clone()),
            client_ids,
            http,
            browser: None,
            overrides: HashMap::new(),
            managers: Mutex::default(),
        }
    }

    /// Lets sign-ins open the system browser.
    #[must_use]
    pub fn with_browser(mut self, browser: Arc<dyn BrowserOpener>) -> Self {
        self.browser = Some(browser);
        self
    }

    /// Sends `issuer`'s requests to `endpoints` instead, for tests against
    /// a fake authorization server.
    #[must_use]
    pub fn with_endpoints(mut self, issuer: &'static str, endpoints: Endpoints) -> Self {
        self.overrides.insert(issuer, endpoints);
        self
    }

    /// A shorter cooldown between browser launches, for tests.
    #[must_use]
    pub fn with_flow(mut self, flow: OAuthFlow) -> Self {
        self.flow = flow;
        self
    }

    /// The sign-in request for a mail host: its issuer, this build's client,
    /// every mail scope, and the address as the login hint.
    ///
    /// # Errors
    /// `NotConfigured` for a host no issuer serves or an issuer this build
    /// has no client for.
    pub(crate) fn request_for(
        &self,
        host: &str,
        username: &str,
    ) -> Result<(FlowRequest, &'static str), OAuthError> {
        let details = host_details(host, Protocol::Imap)
            .ok_or(OAuthError::NotConfigured { issuer: "unknown" })?;
        let client = self.client_ids.get(details.issuer.client)?.clone();
        let request = FlowRequest {
            endpoints: self
                .overrides
                .get(details.issuer.id)
                .cloned()
                .unwrap_or_else(|| Endpoints::from(details.issuer)),
            client,
            scope: details.all_scopes,
            login_hint: Some(username.to_owned()),
        };
        Ok((request, details.issuer.id))
    }
}

impl AccountService {
    /// Turns on `OAuth2` accounts. Without it, they fail with `NotConfigured`.
    #[must_use]
    pub fn with_oauth(mut self, context: OAuthContext) -> Self {
        self.oauth = Some(Arc::new(context));
        self
    }

    /// The token store over this service's database and keychain.
    #[must_use]
    pub fn token_store(&self) -> TokenStore {
        TokenStore::new(Arc::clone(&self.store), Arc::clone(&self.credentials))
    }

    // ANCHOR: token_manager
    /// The account's token manager, made from its `OAuth2` server: the host
    /// names the issuer, the issuer the client, and the username the grant.
    /// (IMAP and SMTP of one account share it and its scopes.)
    ///
    /// # Errors
    /// `OAuth(NotConfigured)` without a registration for the issuer, or for
    /// a host no issuer serves.
    pub(crate) fn token_manager(
        &self,
        server: &ServerRow,
    ) -> Result<Arc<TokenManager>, AccountsError> {
        let context = self
            .oauth
            .as_ref()
            .ok_or(OAuthError::NotConfigured { issuer: "oauth" })?;
        let mut managers = context
            .managers
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(manager) = managers.get(&server.account_id) {
            return Ok(Arc::clone(manager));
        }
        let username = server.username.clone().unwrap_or_default();
        let (request, issuer) = context.request_for(&server.host, &username)?;
        let key = GrantKey {
            account: server.account_id,
            issuer: issuer.to_owned(),
            username,
        };
        let manager = TokenManager::new(key, request, context.http.clone(), self.token_store());
        let manager = Arc::new(manager.with_events(Arc::clone(&self.events)));
        managers.insert(server.account_id, Arc::clone(&manager));
        Ok(manager)
    }
    // ANCHOR_END: token_manager

    /// Uses `manager` for `account`, for tests whose provider is a fake.
    #[cfg(test)]
    pub(crate) fn plant_token_manager(&self, account: AccountId, manager: Arc<TokenManager>) {
        if let Some(context) = &self.oauth {
            let mut managers = context
                .managers
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            managers.insert(account, manager);
        }
    }
}
