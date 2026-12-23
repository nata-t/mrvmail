//! What the account service needs for `OAuth2` accounts: the app's client
//! registrations, an HTTP client for token requests, and one token manager
//! per account, made on first use (`OAuth2Module.initFromHostname`).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mrv_net::HttpClient;
use mrv_store::ServerRow;
use mrv_types::AccountId;

use super::AccountService;
use crate::oauth::{
    Endpoints, FlowRequest, GrantKey, OAuthError, TokenManager, TokenStore, host_details,
};
use crate::{AccountsError, ClientIds};

/// Shared by every clone of the service.
pub struct OAuthContext {
    client_ids: ClientIds,
    http: HttpClient,
    managers: Mutex<HashMap<AccountId, Arc<TokenManager>>>,
}

impl OAuthContext {
    #[must_use]
    pub fn new(client_ids: ClientIds, http: HttpClient) -> Self {
        Self {
            client_ids,
            http,
            managers: Mutex::default(),
        }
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
        let details = host_details(&server.host, server.protocol)
            .ok_or(OAuthError::NotConfigured { issuer: "unknown" })?;
        let client = context.client_ids.get(details.issuer.client)?.clone();
        let username = server.username.clone().unwrap_or_default();
        let key = GrantKey {
            account: server.account_id,
            issuer: details.issuer.id.to_owned(),
            username: username.clone(),
        };
        let request = FlowRequest {
            endpoints: Endpoints::from(details.issuer),
            client,
            scope: details.all_scopes,
            login_hint: Some(username),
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
