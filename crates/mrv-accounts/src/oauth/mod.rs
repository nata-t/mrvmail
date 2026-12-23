//! `OAuth2` sign-in for Google and Microsoft (Phase 7): client registrations,
//! and from later steps the provider table, PKCE, the loopback redirect and
//! token handling (`OAuth2.sys.mjs`, `OAuth2Module.sys.mjs`).
mod auth_state;
mod authorize;
mod browser;
mod client_ids;
mod error;
mod flow;
mod flow_gate;
#[cfg(test)]
mod harness_tests;
mod loopback;
mod loopback_http;
mod pkce;
mod providers;
mod refresher;
mod scopes;
mod token_client;
mod token_manager;
mod token_reply;
mod token_store;

pub use auth_state::{AUTH_STATE_KEY, NEEDS_AUTH};
pub use authorize::{AuthCode, AuthRequest, RedirectCheck, authorization_url, parse_redirect};
pub use browser::BrowserOpener;
pub use client_ids::{ClientCredentials, ClientIds, ClientKey};
pub use error::OAuthError;
pub use flow::{Endpoints, FlowRequest, OAuthFlow, TokenSet, token_endpoint};
pub use flow_gate::COOLDOWN;
pub use loopback::{LoopbackListener, REDIRECT_TIMEOUT};
pub use pkce::{PkceVerifier, random_state};
pub use providers::{
    GOOGLE, HostOAuth, IssuerDetails, MICROSOFT, RedirectHost, host_details, issuer_by_id,
};
pub use refresher::{MIN_GAP, REFRESH_AHEAD, spawn_refresher};
pub use scopes::ScopeSet;
pub use token_client::{
    TOKEN_TIMEOUT, TokenEndpoint, TokenResponse, exchange_code, granted_scope, refresh,
};
pub use token_manager::{AccessToken, GRACE, TokenManager};
pub use token_store::{GRANTED_SCOPE_KEY, GrantKey, StoredGrant, TokenStore};
