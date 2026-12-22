use mrv_net::{Dialer, SaslClient, TlsPolicy, mechanisms_for};
use mrv_types::{AuthMethod, Protocol};

use super::smtp_session::SmtpSession;
use super::{LOGIN_TIMEOUT, VerifyError};
use crate::{Secret, ServerConfig};

// ANCHOR: verify_smtp
/// Proves that the outgoing `server` accepts the username and `secret`:
/// the `220` greeting, `EHLO`, `STARTTLS` and `EHLO` again when asked for,
/// then `AUTH` with each mechanism the sign-in method prefers and the
/// server lists (`SmtpClient._preferredAuthMethods` filtered by the `AUTH`
/// line). With no sign-in, or a server that lists no `AUTH` at all, the
/// `EHLO` is enough, as `_authenticateUser` decides. Thunderbird never
/// checks SMTP during setup; we do.
///
/// # Errors
///
/// [`VerifyError::AuthFailed`] when every mechanism was refused,
/// `StartTlsMissing`, `Cert`, `Network`, or `Timeout`.
pub async fn verify_smtp(
    dialer: &impl Dialer,
    server: &ServerConfig,
    secret: &Secret,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    tokio::time::timeout(LOGIN_TIMEOUT, login(dialer, server, secret, tls))
        .await
        .map_err(|_| VerifyError::Timeout)?
}
// ANCHOR_END: verify_smtp

async fn login(
    dialer: &impl Dialer,
    server: &ServerConfig,
    secret: &Secret,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    let mut session = SmtpSession::connect(dialer, server, tls).await?;
    let result = sign_in(&mut session, server, secret).await;
    session.quit().await;
    result
}

async fn sign_in(
    session: &mut SmtpSession,
    server: &ServerConfig,
    secret: &Secret,
) -> Result<(), VerifyError> {
    if server.auth == AuthMethod::None {
        return Ok(());
    }
    let preferred = mechanisms_for(server.auth, Protocol::Smtp);
    if preferred.is_empty() {
        // TODO(phase-7.4.3): OAuth2 logins.
        return Err(VerifyError::AuthFailed);
    }
    if session.auth_mechanisms.is_empty() {
        return Ok(());
    }
    let offered: Vec<_> = preferred
        .iter()
        .copied()
        .filter(|m| session.auth_mechanisms.iter().any(|name| name == m.name()))
        .collect();
    for mechanism in offered {
        let mut client = SaslClient::new(mechanism, &server.username, secret.expose());
        if session.authenticate(&mut client, mechanism).await? {
            return Ok(());
        }
        tracing::debug!(
            host = %server.host,
            mechanism = mechanism.name(),
            "SMTP login refused, trying the next mechanism"
        );
    }
    Err(VerifyError::AuthFailed)
}

#[cfg(test)]
#[path = "smtp_login_tests.rs"]
mod tests;
