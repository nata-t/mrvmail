//! What the fake authorization server remembers between requests.
use std::collections::HashMap;

use super::TokenRegistry;

/// Whether the fake "user" approves on the consent page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Decision {
    #[default]
    Approve,
    /// Redirects with `error=access_denied`.
    Deny,
}

/// How the server behaves (`OAuth2Server`'s constructor options).
#[derive(Clone, Debug)]
pub struct FakeOAuthOptions {
    pub client_id: String,
    /// Required on token requests when set; must be absent when not.
    pub client_secret: Option<String>,
    /// Every refresh returns a new refresh token (`rotateTokens`).
    pub rotate_tokens: bool,
    /// `expires_in` in token answers (`expiry`); `None` leaves it out.
    pub expires_in: Option<u64>,
    pub decision: Decision,
    /// The RFC 9207 `iss` added to redirects.
    pub issuer: Option<String>,
    /// The scope granted, when not the one requested.
    pub granted_scope: Option<String>,
}

impl Default for FakeOAuthOptions {
    fn default() -> Self {
        Self {
            client_id: "test_client_id".to_owned(),
            client_secret: None,
            rotate_tokens: false,
            expires_in: Some(3600),
            decision: Decision::Approve,
            issuer: None,
            granted_scope: None,
        }
    }
}

/// A code waiting to be traded.
#[derive(Clone, Debug)]
pub(super) struct PendingCode {
    pub challenge: String,
    pub redirect_uri: String,
    pub scope: String,
}

#[derive(Debug, Default)]
pub(super) struct State {
    pub options: FakeOAuthOptions,
    /// Codes are single-use (`SingleUseMap`).
    pub codes: HashMap<String, PendingCode>,
    /// Valid refresh tokens and their scope.
    pub refresh_tokens: HashMap<String, String>,
    pub registry: TokenRegistry,
    pub issued: u32,
    pub authorize_requests: u32,
    pub code_grants: u32,
    pub refresh_grants: u32,
}

impl State {
    /// A new access token, valid in the registry for `scope`.
    pub fn issue_access_token(&mut self, scope: &str) -> String {
        self.issued += 1;
        let token = format!("access_token_{}", self.issued);
        self.registry.grant(&token, scope);
        token
    }

    /// A new refresh token for `scope`.
    pub fn issue_refresh_token(&mut self, scope: &str) -> String {
        self.issued += 1;
        let token = format!("refresh_token_{}", self.issued);
        self.refresh_tokens.insert(token.clone(), scope.to_owned());
        token
    }
}
