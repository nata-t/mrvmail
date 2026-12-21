use mrv_types::{AuthMethod, Protocol, Security};
use serde::{Deserialize, Serialize};

// ANCHOR: server_config
/// One server an account talks to, as found by discovery or typed by the user
/// (`AccountConfig.createNewIncoming` / `createNewOutgoing`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct ServerConfig {
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    pub security: Security,
    /// The method to try first.
    pub auth: AuthMethod,
    /// Methods the server also offers, tried in order when `auth` fails
    /// (`ConfigVerifier.tryNextLogon`).
    pub auth_alternatives: Vec<AuthMethod>,
    /// May hold placeholders such as `%EMAILLOCALPART%` until they are replaced.
    pub username: String,
}
// ANCHOR_END: server_config

impl ServerConfig {
    /// Every field the login needs is filled in (`AccountConfig.isComplete`
    /// for one server).
    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.host.is_empty() && self.port != 0 && !self.username.is_empty()
    }

    /// Signing in to this server never asks for a password
    /// (`authDoesNotRequirePassword`; GSSAPI isn't supported).
    #[must_use]
    pub fn needs_no_password(&self) -> bool {
        matches!(self.auth, AuthMethod::None | AuthMethod::OAuth2)
    }
}

/// Where a config came from, shown on the "Configuration found" card.
/// Thunderbird's `source` plus its `subSource` for XML configs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ConfigSource {
    /// The provider's own autoconfig host (`xml-from-isp-https` / `-http`).
    Isp { https: bool },
    /// Thunderbird's public ISPDB (`xml-from-db`).
    Ispdb,
    /// The ISPDB or provider entry for the domain's MX host.
    Mx,
    /// Probed by guessing (`kSourceGuess`).
    Guess,
    /// Typed by the user (`kSourceUser`).
    User,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imap() -> ServerConfig {
        ServerConfig {
            protocol: Protocol::Imap,
            host: "imap.example.com".into(),
            port: 993,
            security: Security::Tls,
            auth: AuthMethod::Password,
            auth_alternatives: vec![],
            username: "%EMAILADDRESS%".into(),
        }
    }

    #[test]
    fn a_server_is_complete_with_host_port_and_username() {
        assert!(imap().is_complete());
        assert!(
            !ServerConfig {
                host: String::new(),
                ..imap()
            }
            .is_complete()
        );
        assert!(!ServerConfig { port: 0, ..imap() }.is_complete());
        assert!(
            !ServerConfig {
                username: String::new(),
                ..imap()
            }
            .is_complete()
        );
    }

    #[test]
    fn only_none_and_oauth2_skip_the_password() {
        assert!(!imap().needs_no_password());
        assert!(
            ServerConfig {
                auth: AuthMethod::OAuth2,
                ..imap()
            }
            .needs_no_password()
        );
        assert!(
            ServerConfig {
                auth: AuthMethod::None,
                ..imap()
            }
            .needs_no_password()
        );
        assert!(
            !ServerConfig {
                auth: AuthMethod::CramMd5,
                ..imap()
            }
            .needs_no_password()
        );
    }

    #[test]
    fn the_source_serializes_with_a_kind_tag() {
        let json = serde_json::to_string(&ConfigSource::Isp { https: true }).unwrap();
        assert_eq!(json, r#"{"kind":"isp","https":true}"#);
        assert_eq!(
            serde_json::to_string(&ConfigSource::Ispdb).unwrap(),
            r#"{"kind":"ispdb"}"#
        );
    }
}
