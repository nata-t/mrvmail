use mrv_types::Protocol;

use super::Secret;

/// The keychain `service` attribute of every mrvmail entry.
pub const CREDENTIAL_SERVICE: &str = "mrvmail";

// ANCHOR: credential_key
/// Names one keychain entry. `user` is `<protocol>://<username>@<host>:<port>`,
/// the same idea as Thunderbird's login origin (`imap://host` plus the
/// username), with the port so two servers on one host stay apart.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CredentialKey {
    pub service: &'static str,
    pub user: String,
}
// ANCHOR_END: credential_key

impl CredentialKey {
    #[must_use]
    pub fn for_server(protocol: Protocol, username: &str, host: &str, port: u16) -> Self {
        Self {
            service: CREDENTIAL_SERVICE,
            user: format!("{}://{username}@{host}:{port}", protocol.as_db_str()),
        }
    }

    /// The key a stored `servers.credential_ref` names.
    #[must_use]
    pub fn from_ref(credential_ref: &str) -> Self {
        Self {
            service: CREDENTIAL_SERVICE,
            user: credential_ref.to_owned(),
        }
    }

    /// What `servers.credential_ref` stores: the entry's name, never the secret.
    #[must_use]
    pub fn as_ref_str(&self) -> &str {
        &self.user
    }
}

/// Why the keychain couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    /// No keychain runs, or it is locked and stayed locked. There is no
    /// plaintext fallback (decision 0020): the user must start or unlock it.
    #[error("the system keychain is unavailable: {0}")]
    Unavailable(String),

    /// The keychain answered, but with something unusable, such as two
    /// entries for one key or a value that isn't text.
    #[error("the system keychain failed: {0}")]
    Failed(String),
}

// ANCHOR: credential_store
/// Where secrets live. The calls block (the keychain is a D-Bus service), so
/// async callers run them with `spawn_blocking`.
pub trait CredentialStore: Send + Sync {
    /// The stored secret, or `None` if there is no entry.
    ///
    /// # Errors
    ///
    /// [`CredentialError`] if the keychain can't be read.
    fn get(&self, key: &CredentialKey) -> Result<Option<Secret>, CredentialError>;

    /// Stores or replaces the secret.
    ///
    /// # Errors
    ///
    /// [`CredentialError`] if the keychain can't be written.
    fn set(&self, key: &CredentialKey, secret: &Secret) -> Result<(), CredentialError>;

    /// Removes the entry; returns whether there was one.
    ///
    /// # Errors
    ///
    /// [`CredentialError`] if the keychain can't be written.
    fn delete(&self, key: &CredentialKey) -> Result<bool, CredentialError>;
}
// ANCHOR_END: credential_store

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_names_protocol_user_host_and_port() {
        let key =
            CredentialKey::for_server(Protocol::Imap, "ann@example.com", "imap.example.com", 993);
        assert_eq!(key.service, "mrvmail");
        assert_eq!(key.user, "imap://ann@example.com@imap.example.com:993");
        assert_eq!(CredentialKey::from_ref(key.as_ref_str()), key);
    }

    #[test]
    fn incoming_and_outgoing_on_one_host_get_two_keys() {
        let imap = CredentialKey::for_server(Protocol::Imap, "ann", "mail.example.com", 993);
        let smtp = CredentialKey::for_server(Protocol::Smtp, "ann", "mail.example.com", 465);
        assert_ne!(imap, smtp);
    }

    #[test]
    fn errors_say_what_to_fix_without_a_secret() {
        let error = CredentialError::Unavailable("no Secret Service on the bus".into());
        assert_eq!(
            error.to_string(),
            "the system keychain is unavailable: no Secret Service on the bus"
        );
    }
}
