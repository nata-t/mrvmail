use mrv_net::{CertProblem, CertProblemKind};
use mrv_types::{CancelToken, CertIssue, ServerRole, SetupFailure};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::oauth::SetupTokens;

use crate::{AccountConfig, Pins, Secret, ServerConfig, VerifyError};

/// A certificate the last verification was refused for, waiting for the
/// user's decision.
pub(super) struct PendingCert {
    pub role: ServerRole,
    pub host: String,
    pub problem: CertProblem,
}

/// A browser sign-in waiting in the background.
pub(super) struct OAuthRun {
    pub cancel: CancelToken,
    pub task: JoinHandle<()>,
}

/// One account setup in memory, from the email step to `finish_setup`.
pub(super) struct Session {
    pub cancel: CancelToken,
    /// Becomes `true` when the lookup (discovery, then guessing) ended.
    pub lookup_done: watch::Receiver<bool>,
    /// What was found or guessed, then what the user edited.
    pub config: Option<AccountConfig>,
    pub pins: Pins,
    pub pending_cert: Option<PendingCert>,
    /// The config as it signed in, and the password that did.
    pub verified: Option<(AccountConfig, Secret)>,
    pub oauth: Option<OAuthRun>,
    /// The tokens of a browser sign-in that verified.
    pub oauth_tokens: Option<SetupTokens>,
}

impl Session {
    pub(super) fn new(cancel: CancelToken, lookup_done: watch::Receiver<bool>) -> Self {
        Self {
            cancel,
            lookup_done,
            config: None,
            pins: Pins::default(),
            pending_cert: None,
            verified: None,
            oauth: None,
            oauth_tokens: None,
        }
    }

    /// Trusts `problem`'s certificate for `role`, and for the other server
    /// too when it is on the same host (one certificate serves both).
    pub(super) fn pin(&mut self, pending: &PendingCert) {
        let sha256 = Some(pending.problem.sha256);
        for role in [ServerRole::Incoming, ServerRole::Outgoing] {
            let same_host = self
                .config
                .as_ref()
                .is_some_and(|c| server_in(c, role).host.eq_ignore_ascii_case(&pending.host));
            if role == pending.role || same_host {
                match role {
                    ServerRole::Incoming => self.pins.incoming = sha256,
                    ServerRole::Outgoing => self.pins.outgoing = sha256,
                }
            }
        }
    }
}

/// The config's server in `role`.
pub(super) fn server_in(config: &AccountConfig, role: ServerRole) -> &ServerConfig {
    match role {
        ServerRole::Incoming => &config.incoming,
        ServerRole::Outgoing => &config.outgoing,
    }
}

/// What the UI hears about a failed login on `server`.
pub(super) fn failure_of(error: &VerifyError, server: &ServerConfig) -> SetupFailure {
    match error {
        VerifyError::AuthFailed | VerifyError::OAuth(_) => SetupFailure::AuthFailed,
        VerifyError::OAuthRejected { server_text } => SetupFailure::OAuthRejected {
            server_text: server_text.clone(),
        },
        VerifyError::StartTlsMissing => SetupFailure::StartTlsMissing,
        VerifyError::NotTls => SetupFailure::NoTlsOnPort { port: server.port },
        VerifyError::NoGreeting => SetupFailure::NoGreeting { port: server.port },
        VerifyError::Network(_) => SetupFailure::Network,
        VerifyError::Timeout => SetupFailure::Timeout,
        VerifyError::Cert(problem) => SetupFailure::Certificate {
            host: server.host.clone(),
            port: server.port,
            issue: issue(problem.kind),
            sha256: problem.sha256.to_string(),
            overridable: problem.is_overridable(),
        },
    }
}

fn issue(kind: CertProblemKind) -> CertIssue {
    match kind {
        CertProblemKind::Untrusted => CertIssue::Untrusted,
        CertProblemKind::Expired => CertIssue::Expired,
        CertProblemKind::HostMismatch => CertIssue::HostMismatch,
    }
}
