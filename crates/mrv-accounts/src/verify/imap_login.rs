use mrv_net::{Dialer, SaslClient, SaslMechanism, TlsPolicy, mechanisms_for};
use mrv_types::{AuthMethod, Protocol};
use zeroize::Zeroizing;

use super::imap_session::{ImapSession, Status};
use super::{LOGIN_TIMEOUT, VerifyError};
use crate::{Secret, ServerConfig};

// ANCHOR: verify_imap
/// Proves that `server` accepts the username and `secret`: connect,
/// `CAPABILITY`, `STARTTLS` when asked for, then each mechanism the sign-in
/// method allows and the server offers, in `ChooseAuthMethod` order. A
/// refused mechanism is marked failed and the next one tried
/// (`MarkAuthMethodAsFailed`). The connection is closed either way.
///
/// # Errors
///
/// [`VerifyError::AuthFailed`] when no mechanism worked, `StartTlsMissing`,
/// `Cert`, `Network`, or `Timeout` after [`LOGIN_TIMEOUT`].
pub async fn verify_imap(
    dialer: &impl Dialer,
    server: &ServerConfig,
    secret: &Secret,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    tokio::time::timeout(LOGIN_TIMEOUT, login(dialer, server, secret, tls))
        .await
        .map_err(|_| VerifyError::Timeout)?
}
// ANCHOR_END: verify_imap

async fn login(
    dialer: &impl Dialer,
    server: &ServerConfig,
    secret: &Secret,
    tls: TlsPolicy,
) -> Result<(), VerifyError> {
    let mut session = ImapSession::connect(dialer, server, tls).await?;
    let result = if session.preauth {
        Ok(())
    } else {
        sign_in(&mut session, server, secret).await
    };
    session.logout().await;
    result
}

async fn sign_in(
    session: &mut ImapSession,
    server: &ServerConfig,
    secret: &Secret,
) -> Result<(), VerifyError> {
    for &mechanism in mechanisms_for(server.auth, Protocol::Imap) {
        if !offered(session, mechanism) {
            continue;
        }
        if try_mechanism(session, mechanism, server, secret).await? == Status::Ok {
            return Ok(());
        }
        tracing::debug!(
            host = %server.host,
            mechanism = mechanism.name(),
            "IMAP login refused, trying the next mechanism"
        );
    }
    Err(refused(server, session.refusal.take()))
}

/// A refused login: for `OAuth2`, with the server's words (a password
/// prompt can't fix it).
pub(super) fn refused(server: &ServerConfig, text: Option<String>) -> VerifyError {
    if server.auth == AuthMethod::OAuth2 {
        VerifyError::OAuthRejected {
            server_text: text.unwrap_or_default(),
        }
    } else {
        VerifyError::AuthFailed
    }
}

/// The server allows `mechanism`: `AUTH=<name>` for SASL, and for the
/// `LOGIN` command no `LOGINDISABLED` (RFC 9051 §6.2.3).
fn offered(session: &ImapSession, mechanism: SaslMechanism) -> bool {
    match mechanism {
        SaslMechanism::ImapLogin => !session.has("LOGINDISABLED"),
        sasl => session.has(&format!("AUTH={}", sasl.name())),
    }
}

async fn try_mechanism(
    session: &mut ImapSession,
    mechanism: SaslMechanism,
    server: &ServerConfig,
    secret: &Secret,
) -> Result<Status, VerifyError> {
    if mechanism != SaslMechanism::ImapLogin {
        let mut client = SaslClient::new(mechanism, &server.username, secret.expose())
            .with_server(&server.host, server.port);
        return session.authenticate(&mut client, mechanism).await;
    }
    let (Some(user), Some(pass)) = (quoted(&server.username), quoted(secret.expose())) else {
        return Ok(Status::No);
    };
    let command = Zeroizing::new(format!("LOGIN {} {}", user.as_str(), pass.as_str()));
    session.command(&command).await
}

/// An IMAP quoted string, or `None` for text a quoted string can't hold
/// (CR, LF or NUL; RFC 9051 §4.3).
fn quoted(text: &str) -> Option<Zeroizing<String>> {
    if text.contains(['\r', '\n', '\0']) {
        return None;
    }
    let mut quoted = Zeroizing::new(String::with_capacity(text.len() + 2));
    quoted.push('"');
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    Some(quoted)
}

#[cfg(test)]
#[path = "imap_login_tests.rs"]
mod tests;
