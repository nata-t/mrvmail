use serde::{Deserialize, Serialize};

use super::{ConfigSource, ServerConfig};

// ANCHOR: account_config
/// A complete set of server settings for one address: what discovery returns,
/// what the user edits, and what the verifier proves (`AccountConfig.sys.mjs`,
/// without the Exchange and OWA fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AccountConfig {
    pub incoming: ServerConfig,
    /// Other incoming servers the config listed, in its order.
    pub incoming_alternatives: Vec<ServerConfig>,
    pub outgoing: ServerConfig,
    pub outgoing_alternatives: Vec<ServerConfig>,
    pub identity: IdentityDraft,
    pub source: ConfigSource,
    /// The provider's name, such as "Fastmail" (`displayName`).
    pub display_name: String,
    /// The mail domains the config covers.
    pub domains: Vec<String>,
}
// ANCHOR_END: account_config

/// The sender identity a new account starts with. Until placeholders are
/// replaced it holds `%REALNAME%` and `%EMAILADDRESS%`, as Thunderbird's
/// constructor does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct IdentityDraft {
    pub real_name: String,
    pub email: String,
}

impl Default for IdentityDraft {
    fn default() -> Self {
        Self {
            real_name: "%REALNAME%".into(),
            email: "%EMAILADDRESS%".into(),
        }
    }
}

impl AccountConfig {
    /// Both servers have what a login needs (`isComplete`).
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.incoming.is_complete() && self.outgoing.is_complete()
    }

    /// Both servers sign in through the browser, so the password step is
    /// skipped (`isOauthOnly`).
    #[must_use]
    pub fn is_oauth_only(&self) -> bool {
        use mrv_types::AuthMethod::OAuth2;
        self.incoming.auth == OAuth2 && self.outgoing.auth == OAuth2
    }

    /// Neither server asks for a password (`usesPasswordlessAuthentication`).
    #[must_use]
    pub fn needs_no_password(&self) -> bool {
        self.incoming.needs_no_password() && self.outgoing.needs_no_password()
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::{AuthMethod, Protocol, Security};

    use super::*;

    fn server(protocol: Protocol, port: u16) -> ServerConfig {
        ServerConfig {
            protocol,
            host: "mail.example.com".into(),
            port,
            security: Security::Tls,
            auth: AuthMethod::Password,
            auth_alternatives: vec![],
            username: "%EMAILADDRESS%".into(),
        }
    }

    fn config() -> AccountConfig {
        AccountConfig {
            incoming: server(Protocol::Imap, 993),
            incoming_alternatives: vec![],
            outgoing: server(Protocol::Smtp, 465),
            outgoing_alternatives: vec![],
            identity: IdentityDraft::default(),
            source: ConfigSource::Guess,
            display_name: "example.com".into(),
            domains: vec!["example.com".into()],
        }
    }

    #[test]
    fn a_new_identity_holds_placeholders() {
        let identity = IdentityDraft::default();
        assert_eq!(
            (identity.real_name.as_str(), identity.email.as_str()),
            ("%REALNAME%", "%EMAILADDRESS%")
        );
    }

    #[test]
    fn a_config_is_complete_only_when_both_servers_are() {
        let mut config = config();
        assert!(config.is_complete());
        config.outgoing.host.clear();
        assert!(!config.is_complete());
    }

    #[test]
    fn oauth_only_needs_both_servers_on_oauth() {
        let mut config = config();
        config.incoming.auth = AuthMethod::OAuth2;
        assert!(!config.is_oauth_only());
        config.outgoing.auth = AuthMethod::OAuth2;
        assert!(config.is_oauth_only() && config.needs_no_password());
    }

    #[test]
    fn an_open_relay_with_a_password_inbox_still_needs_one() {
        let mut config = config();
        config.outgoing.auth = AuthMethod::None;
        assert!(!config.needs_no_password());
    }
}
