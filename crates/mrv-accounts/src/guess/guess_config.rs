use mrv_net::Dialer;
use mrv_types::{AuthMethod, CancelToken, Protocol, Security, ServerRole};

use super::{
    Detected, Found, GuessError, GuessOptions, HostDetector, all_tries, choose_best_auth_method,
    incoming_hostnames, incoming_try_order, outgoing_hostnames, outgoing_try_order,
};
use crate::model::{AccountConfig, ConfigSource, IdentityDraft, ServerConfig};

/// Which servers to guess (`which` in `guessConfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Incoming,
    Outgoing,
    Both,
}

impl Which {
    fn includes(self, role: ServerRole) -> bool {
        match (self, role) {
            (Self::Both, _) => true,
            (Self::Incoming, role) => role == ServerRole::Incoming,
            (Self::Outgoing, role) => role == ServerRole::Outgoing,
        }
    }
}

/// What guessing needs: a dialer (tests map host names to fakes), the
/// `autoconfig.guess_*` options and the setup's cancel token.
pub struct Guesser<D> {
    pub dialer: D,
    pub options: GuessOptions,
    pub cancel: CancelToken,
}

impl<D: Dialer> Guesser<D> {
    #[must_use]
    pub fn new(dialer: D, options: GuessOptions, cancel: CancelToken) -> Self {
        Self {
            dialer,
            options,
            cancel,
        }
    }
}

// ANCHOR: guess_config
/// Guesses the servers for `domain` (`guessConfig`). `partial` is what is
/// already known: a side's host is kept when set (only that host is
/// tried), and its port, encryption and auth method are kept when its port
/// is set. It comes back unchanged when its incoming server signs in with
/// `OAuth2`, since such providers don't need guessing.
///
/// # Errors
///
/// [`GuessError::NotFound`] when a side finds no server (the other side is
/// then dropped), [`GuessError::Cancelled`] when cancelled.
pub async fn guess_config<D: Dialer>(
    cx: &Guesser<D>,
    domain: &str,
    partial: Option<AccountConfig>,
    which: Which,
) -> Result<AccountConfig, GuessError> {
    if let Some(config) = partial
        .as_ref()
        .filter(|c| c.incoming.auth == AuthMethod::OAuth2)
    {
        return Ok(config.clone());
    }
    let domain: String = domain.split_whitespace().collect();
    let mut config = partial.unwrap_or_else(|| blank_config(&domain));
    config.source = ConfigSource::Guess;
    let incoming = when(
        which.includes(ServerRole::Incoming),
        detect_side(cx, &domain, &config.incoming, ServerRole::Incoming),
    );
    let outgoing = when(
        which.includes(ServerRole::Outgoing),
        detect_side(cx, &domain, &config.outgoing, ServerRole::Outgoing),
    );
    let (incoming, outgoing) = tokio::try_join!(incoming, outgoing)?;
    if let Some(detected) = incoming {
        apply(
            &mut config.incoming,
            &mut config.incoming_alternatives,
            &detected,
        );
    }
    if let Some(detected) = outgoing {
        apply(
            &mut config.outgoing,
            &mut config.outgoing_alternatives,
            &detected,
        );
    }
    Ok(config)
}
// ANCHOR_END: guess_config

/// A side's port, encryption and auth count as given when its port is set.
fn given(server: &ServerConfig) -> Option<(u16, Security, AuthMethod)> {
    (server.port != 0).then_some((server.port, server.security, server.auth))
}

/// Runs `side` only when it is `wanted`.
async fn when(
    wanted: bool,
    side: impl Future<Output = Result<Detected, GuessError>>,
) -> Result<Option<Detected>, GuessError> {
    if !wanted {
        return Ok(None);
    }
    side.await.map(Some)
}

async fn detect_side<D: Dialer>(
    cx: &Guesser<D>,
    domain: &str,
    server: &ServerConfig,
    role: ServerRole,
) -> Result<Detected, GuessError> {
    let hosts = match (server.host.is_empty(), role) {
        (false, _) => vec![server.host.clone()],
        (true, ServerRole::Incoming) => incoming_hostnames(domain),
        (true, ServerRole::Outgoing) => outgoing_hostnames(domain),
    };
    let (port, security) = given(server).map_or((None, None), |(p, s, _)| (Some(p), Some(s)));
    let entries = match role {
        ServerRole::Incoming => incoming_try_order(security, port),
        ServerRole::Outgoing => outgoing_try_order(security, port),
    };
    let tries = all_tries(&hosts, &entries, cx.options.ssl_only);
    let detector = HostDetector::new(&cx.dialer, cx.options.timeout);
    detector.run(&tries, &cx.cancel).await
}

/// Writes the detected servers into `server` and its alternatives
/// (`hostTryToAccountServer`); a given auth method is kept.
fn apply(server: &mut ServerConfig, alternatives: &mut Vec<ServerConfig>, detected: &Detected) {
    let given_auth = given(server).map(|(_, _, auth)| auth);
    let template = server.clone();
    *server = guessed_server(&template, &detected.best, given_auth);
    for found in &detected.alternatives {
        alternatives.push(guessed_server(&template, found, None));
    }
}

fn guessed_server(
    template: &ServerConfig,
    found: &Found,
    auth: Option<AuthMethod>,
) -> ServerConfig {
    let (auth, auth_alternatives) = match auth {
        Some(auth) => (
            auth,
            found
                .auth_methods
                .iter()
                .copied()
                .filter(|m| *m != auth)
                .collect(),
        ),
        None => choose_best_auth_method(&found.auth_methods),
    };
    ServerConfig {
        protocol: found.try_.protocol,
        host: found.try_.host.clone(),
        port: found.try_.port,
        security: found.try_.security,
        auth,
        auth_alternatives,
        username: template.username.clone(),
    }
}

/// A config with nothing known but the domain, as `new AccountConfig()`.
fn blank_config(domain: &str) -> AccountConfig {
    let server = |protocol| ServerConfig {
        protocol,
        host: String::new(),
        port: 0,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: Vec::new(),
        username: "%EMAILADDRESS%".into(),
    };
    AccountConfig {
        incoming: server(Protocol::Imap),
        incoming_alternatives: Vec::new(),
        outgoing: server(Protocol::Smtp),
        outgoing_alternatives: Vec::new(),
        identity: IdentityDraft::default(),
        source: ConfigSource::Guess,
        display_name: domain.to_owned(),
        domains: vec![domain.to_owned()],
    }
}

#[cfg(test)]
#[path = "guess_config_tests.rs"]
mod tests;
