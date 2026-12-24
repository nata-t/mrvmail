//! The progress of adding an account, as the setup session reports it
//! (`views/email.mjs` `#states`: looking up, found, guessing, verifying).

use serde::{Deserialize, Serialize};

use crate::ServerRole;

// ANCHOR: setup_stage
/// Where one account setup is. Sent with its setup ID on every change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SetupStage {
    /// Asking the provider, the ISPDB and the MX host.
    LookingUp,
    /// Probing `host:port`, when nothing was published (guessing).
    Guessing { host: String, port: u16 },
    /// A config was found or guessed; the UI fetches it.
    Found,
    /// Neither lookup nor guessing found servers: the manual form.
    NotFound,
    /// Signing in to the servers with the password.
    Verifying,
    /// Both logins worked; the account can be saved.
    Verified,
    /// A login failed on the `role` server.
    Failed {
        role: ServerRole,
        failure: SetupFailure,
    },
    /// The provider's sign-in page is open in the browser. "Open the browser
    /// again" may be offered after `reopen_after_ms` (the cooldown).
    WaitingForBrowser {
        provider: OAuthProvider,
        reopen_after_ms: u32,
    },
    /// The browser sign-in didn't give tokens.
    OAuthFailed { failure: OAuthFailure },
}
// ANCHOR_END: setup_stage

/// The providers mrvmail signs in to with `OAuth2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum OAuthProvider {
    Google,
    Microsoft,
}

/// Why a browser sign-in failed, for the inline error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OAuthFailure {
    /// The user clicked Cancel (or No) on the provider's page.
    Denied,
    /// Nobody came back from the browser within five minutes.
    TimedOut,
    /// No browser could be opened.
    NoBrowser,
    /// The browser was opened moments ago; try again shortly.
    TooSoon,
    /// The provider refused, with its own words.
    Refused { message: String },
    /// The provider couldn't be reached.
    Network,
}

/// Why a login failed, for the error copy and the certificate dialog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SetupFailure {
    /// The username or password was refused.
    AuthFailed,
    /// STARTTLS was asked for but the server doesn't offer it.
    StartTlsMissing,
    // ANCHOR: tls_mismatch
    /// SSL/TLS was asked for, but the server on `port` answered in plain
    /// text: the port expects STARTTLS or no encryption.
    NoTlsOnPort { port: u16 },
    /// STARTTLS or no encryption was asked for, but the server on `port`
    /// sent no greeting: it is likely waiting for SSL/TLS.
    NoGreeting { port: u16 },
    // ANCHOR_END: tls_mismatch
    /// The certificate was refused. `sha256` is the colon-hex fingerprint
    /// the user compares; only `overridable` ones may be trusted.
    Certificate {
        host: String,
        port: u16,
        issue: CertIssue,
        sha256: String,
        overridable: bool,
    },
    /// The server couldn't be reached or broke the protocol.
    Network,
    /// The server didn't answer in time.
    Timeout,
    /// The server refused a fresh `OAuth2` token too, with its words: for
    /// example SMTP AUTH disabled in a Microsoft 365 tenant.
    OAuthRejected { server_text: String },
}

/// What is wrong with a certificate (`mrv_net::CertProblemKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CertIssue {
    Untrusted,
    Expired,
    HostMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_serialize_with_a_kind_tag() {
        let guessing = SetupStage::Guessing {
            host: "imap.example.com".into(),
            port: 993,
        };
        assert_eq!(
            serde_json::to_value(&guessing).unwrap(),
            serde_json::json!({ "kind": "guessing", "host": "imap.example.com", "port": 993 })
        );
        let failed = SetupStage::Failed {
            role: ServerRole::Outgoing,
            failure: SetupFailure::StartTlsMissing,
        };
        assert_eq!(
            serde_json::to_value(&failed).unwrap(),
            serde_json::json!({ "kind": "failed", "role": "outgoing", "failure": { "kind": "startTlsMissing" } })
        );
        assert_eq!(
            serde_json::to_value(SetupFailure::NoTlsOnPort { port: 10587 }).unwrap(),
            serde_json::json!({ "kind": "noTlsOnPort", "port": 10587 })
        );
    }
}
