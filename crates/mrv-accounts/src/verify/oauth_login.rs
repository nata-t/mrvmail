//! Logins with either a saved password or an `OAuth2` token, and the
//! recovery after a refused token (`SmtpClient._onAuthFailed`,
//! `_oAuthRecoveryStep`).
use std::sync::Arc;

use mrv_net::{Dialer, TlsPolicy};
use mrv_types::ServerRole;

use super::{VerifyError, verify_imap, verify_smtp};
use crate::{Secret, ServerConfig, TokenManager};

/// What a server is signed in with.
#[derive(Clone)]
pub enum Credential {
    Password(Secret),
    /// Access tokens come from the manager, refreshed as needed.
    OAuth(Arc<TokenManager>),
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Password(_) => f.write_str("Credential::Password(***)"),
            Self::OAuth(manager) => write!(f, "Credential::OAuth({})", manager.key().issuer),
        }
    }
}

// ANCHOR: verify_login
/// Signs in to the server in `role` once with `credential`. A refused
/// token is retried once with a fresh one (recovery step 1: the cached
/// token may have been revoked early). A second refusal is reported with
/// the server's words as [`VerifyError::OAuthRejected`]; Thunderbird's step 2,
/// a new browser sign-in, is the UI's "Sign in again", never started from
/// inside a login.
///
/// # Errors
///
/// As [`verify_imap`] and [`verify_smtp`], plus `OAuth` when no access
/// token can be had and `OAuthRejected` after both tries.
pub async fn verify_login(
    dialer: &impl Dialer,
    (role, server): (ServerRole, &ServerConfig),
    credential: &Credential,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    let manager = match credential {
        Credential::Password(secret) => return login(dialer, (role, server), secret, tls).await,
        Credential::OAuth(manager) => manager,
    };
    let token = manager.access_token().await?;
    match login(dialer, (role, server), &token.0, tls).await {
        Err(VerifyError::OAuthRejected { server_text }) => {
            tracing::info!(host = %server.host, %server_text, "token refused; trying a fresh one");
        }
        other => return other,
    }
    manager.invalidate_access_token().await;
    let token = manager.access_token().await?;
    login(dialer, (role, server), &token.0, tls).await
}
// ANCHOR_END: verify_login

async fn login(
    dialer: &impl Dialer,
    (role, server): (ServerRole, &ServerConfig),
    secret: &Secret,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    match role {
        ServerRole::Incoming => verify_imap(dialer, server, secret, tls).await,
        ServerRole::Outgoing => verify_smtp(dialer, server, secret, tls).await,
    }
}
