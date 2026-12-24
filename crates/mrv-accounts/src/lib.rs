//! Accounts: the server and identity model, the account service, and from
//! later steps of Phase 6 credentials, autoconfig discovery, guessing and
//! login verification.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod autoconfig;
mod credentials;
mod error;
mod events;
mod guess;
mod model;
mod oauth;
mod service;
mod settings;
mod verify;

pub use autoconfig::{
    Autoconfig, AutoconfigError, AutoconfigOptions, DEFAULT_ISPDB_URL, IspOptions, discover,
    first_successful, for_mx, from_isp, from_ispdb, parse_client_config,
};
#[cfg(any(test, feature = "test-support"))]
pub use credentials::MemoryStore;
pub use credentials::{
    CREDENTIAL_SERVICE, CredentialError, CredentialKey, CredentialStore, KeyringStore, Secret,
};
pub use error::AccountsError;
pub use events::{AccountEvents, NoEvents};
pub use guess::{
    DEFAULT_GUESS_TIMEOUT, Detected, EHLO_NAME, Found, GuessError, GuessOptions, Guesser,
    HostDetector, HostTry, ProbeError, STAGGER, TryProgress, Which, advertised_auth_methods,
    all_tries, choose_best_auth_method, default_port, guess_config, has_starttls, host_entry,
    incoming_hostnames, incoming_try_order, outgoing_hostnames, outgoing_try_order, probe,
    sort_tries_by_preference,
};
pub use model::{
    AccountConfig, ConfigSource, IdentityDraft, PlaceholderValues, ServerConfig,
    replace_placeholders,
};
pub use oauth::{
    AUTH_STATE_KEY, AccessToken, AuthCode, AuthRequest, BrowserOpener, COOLDOWN, ClientCredentials,
    ClientIds, ClientKey, Endpoints, FlowRequest, GOOGLE, GRACE, GRANTED_SCOPE_KEY, GrantKey,
    HostOAuth, IssuerDetails, LoopbackListener, MICROSOFT, MIN_GAP, NEEDS_AUTH, OAuthError,
    OAuthFlow, PkceVerifier, REDIRECT_TIMEOUT, REFRESH_AHEAD, RedirectCheck, RedirectHost,
    ScopeSet, StoredGrant, TOKEN_TIMEOUT, TokenEndpoint, TokenManager, TokenResponse, TokenSet,
    TokenStore, authorization_url, exchange_code, granted_scope, host_details, issuer_by_id,
    parse_redirect, random_state, refresh, spawn_refresher, token_endpoint,
};
pub use service::{
    AccountDetails, AccountService, AccountSetup, IdentityPatch, IdentityView, ImapLogin,
    MAX_ACCOUNT_NAME, NewAccount, OAuthContext, RemoveOptions, ServerPatch, ServerView, SetupEnv,
};
pub use settings::{
    AccountSettingKey, AccountSettings, DELETE_MODELS, DeleteModel, GUESS_SSL_ONLY,
    GUESS_TIMEOUT_S, ISPDB_URL, IdentitySettingKey, IdentitySettings, SEND_EMAIL_ADDRESS,
    USE_ISPDB, ValueKind, setup_options,
};
pub use verify::{
    ConfigVerifier, Credential, GREETING_TIMEOUT, LOGIN_TIMEOUT, Pins, VerifyError, VerifyFailure,
    verify_imap, verify_login, verify_smtp,
};
