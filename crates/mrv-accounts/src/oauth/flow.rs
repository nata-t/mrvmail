//! The whole browser sign-in: listen, open the browser, wait for the
//! redirect, trade the code (`OAuth2.connect` and `requestAuthorization`
//! with an `ExternalRequest`).
use std::time::Duration;

use mrv_net::HttpClient;
use mrv_types::CancelToken;
use url::Url;

use super::flow_gate::{COOLDOWN, FlowGate};
use super::{
    AuthRequest, BrowserOpener, ClientCredentials, IssuerDetails, LoopbackListener, OAuthError,
    PkceVerifier, REDIRECT_TIMEOUT, RedirectCheck, RedirectHost, ScopeSet, TokenEndpoint,
    authorization_url, exchange_code, granted_scope, parse_redirect, random_state,
};
use crate::Secret;
use crate::autoconfig::cancelled;

/// An issuer's addresses, owned so tests can point them at a fake server.
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub id: String,
    pub auth_endpoint: String,
    pub token_endpoint: String,
    pub issuer_identifier: Option<String>,
    pub redirect_host: RedirectHost,
}

impl From<&IssuerDetails> for Endpoints {
    fn from(issuer: &IssuerDetails) -> Self {
        Self {
            id: issuer.id.to_owned(),
            auth_endpoint: issuer.auth_endpoint.to_owned(),
            token_endpoint: issuer.token_endpoint.to_owned(),
            issuer_identifier: issuer.issuer_identifier.map(str::to_owned),
            redirect_host: issuer.redirect_host,
        }
    }
}

/// One sign-in.
#[derive(Clone, Debug)]
pub struct FlowRequest {
    pub endpoints: Endpoints,
    pub client: ClientCredentials,
    pub scope: ScopeSet,
    /// The address being signed in, pre-filled on the consent page.
    pub login_hint: Option<String>,
}

/// What a sign-in or refresh yields. `Debug` never shows the tokens.
#[derive(Clone, Debug)]
pub struct TokenSet {
    pub access_token: Secret,
    pub refresh_token: Option<Secret>,
    /// Seconds from when it was issued; `None` never expires.
    pub expires_in: Option<u64>,
    pub scope: ScopeSet,
}

/// Runs sign-ins; one per app, shared by every account.
#[derive(Clone, Debug)]
pub struct OAuthFlow {
    http: HttpClient,
    gate: FlowGate,
}

impl OAuthFlow {
    #[must_use]
    pub fn new(http: HttpClient) -> Self {
        Self::with_cooldown(http, COOLDOWN)
    }

    /// A shorter cooldown, for tests.
    #[must_use]
    pub fn with_cooldown(http: HttpClient, cooldown: Duration) -> Self {
        Self {
            http,
            gate: FlowGate::new(cooldown),
        }
    }

    // ANCHOR: run
    /// Signs in through the browser and returns the tokens.
    ///
    /// # Errors
    /// `AlreadyRunning` or `CoolingDown` before anything starts; `Browser`,
    /// `Cancelled`, `TimedOut`, the redirect errors (`StateMismatch`,
    /// `WrongIssuer`, `Denied`, `Server`) and the token errors.
    pub async fn run(
        &self,
        request: &FlowRequest,
        opener: &dyn BrowserOpener,
        cancel: &CancelToken,
    ) -> Result<TokenSet, OAuthError> {
        let guard = self.gate.claim(&request.endpoints.id)?;
        let (listener, redirect_uri) =
            LoopbackListener::bind(request.endpoints.redirect_host).await?;
        let verifier = PkceVerifier::generate();
        let state = random_state();
        let url = auth_url(request, (&state, &verifier, &redirect_uri))?;
        opener.open(&url).map_err(OAuthError::Browser)?;
        guard.launched();
        let check = RedirectCheck {
            expected_state: &state,
            issuer_identifier: request.endpoints.issuer_identifier.as_deref(),
            auth_endpoint: &request.endpoints.auth_endpoint,
        };
        let redirect = tokio::select! {
            redirect = listener.wait_for_redirect(REDIRECT_TIMEOUT, |url| {
                parse_redirect(url, check).is_ok()
            }) => redirect?,
            () = cancelled(cancel) => return Err(OAuthError::Cancelled),
        };
        let code = parse_redirect(&redirect, check)?;
        let endpoint = token_endpoint(request);
        let reply = exchange_code(&self.http, endpoint, &code, (&verifier, &redirect_uri)).await?;
        let scope = granted_scope(&request.scope, reply.scope.as_ref(), endpoint.url);
        Ok(TokenSet {
            access_token: reply.access_token,
            refresh_token: reply.refresh_token,
            expires_in: reply.expires_in,
            scope,
        })
    }
    // ANCHOR_END: run

    /// The HTTP client token requests go through.
    #[must_use]
    pub fn http(&self) -> &HttpClient {
        &self.http
    }
}

/// The token endpoint and client of a request.
#[must_use]
pub fn token_endpoint(request: &FlowRequest) -> TokenEndpoint<'_> {
    TokenEndpoint {
        url: &request.endpoints.token_endpoint,
        client_id: &request.client.client_id,
        client_secret: request.client.client_secret.as_ref(),
    }
}

fn auth_url(
    request: &FlowRequest,
    (state, verifier, redirect_uri): (&str, &PkceVerifier, &str),
) -> Result<Url, OAuthError> {
    authorization_url(&AuthRequest {
        auth_endpoint: &request.endpoints.auth_endpoint,
        client_id: &request.client.client_id,
        scope: &request.scope,
        state,
        challenge: &verifier.challenge(),
        redirect_uri,
        login_hint: request.login_hint.as_deref(),
    })
}
