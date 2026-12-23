//! mrvmail's own `OAuth2` client registrations (decision 0023). Release builds
//! bake the IDs in from CI secrets; debug builds fall back to `.env.local` at
//! the repository root. Thunderbird's IDs are never used.
use std::collections::HashMap;
use std::path::Path;

use super::OAuthError;
use crate::Secret;

/// Which registration an issuer signs in with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClientKey {
    Google,
    Microsoft,
}

impl ClientKey {
    pub const ALL: [Self; 2] = [Self::Google, Self::Microsoft];

    /// The issuer this registration belongs to.
    #[must_use]
    pub fn issuer(self) -> &'static str {
        match self {
            Self::Google => "accounts.google.com",
            Self::Microsoft => "login.microsoftonline.com",
        }
    }

    fn id_var(self) -> &'static str {
        match self {
            Self::Google => "MRV_GOOGLE_CLIENT_ID",
            Self::Microsoft => "MRV_MICROSOFT_CLIENT_ID",
        }
    }

    fn secret_var(self) -> Option<&'static str> {
        match self {
            Self::Google => Some("MRV_GOOGLE_CLIENT_SECRET"),
            Self::Microsoft => None,
        }
    }
}

/// One registration. Google issues a secret to desktop clients that it
/// doesn't treat as confidential; it is sent only when present.
#[derive(Clone, Debug)]
pub struct ClientCredentials {
    pub client_id: String,
    pub client_secret: Option<Secret>,
}

/// The registrations this build has.
#[derive(Clone, Debug, Default)]
pub struct ClientIds {
    clients: HashMap<ClientKey, ClientCredentials>,
}

// ANCHOR: load
impl ClientIds {
    /// The baked-in IDs, then (debug builds only) `.env.local`.
    #[must_use]
    pub fn load() -> Self {
        let baked = Self::from_lookup(baked);
        if cfg!(debug_assertions) && baked.clients.is_empty() {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.local");
            return Self::from_env_file(&path);
        }
        baked
    }

    /// Reads a dotenv file; a missing or unreadable file gives no IDs.
    #[must_use]
    pub fn from_env_file(path: &Path) -> Self {
        let vars: HashMap<String, String> = dotenvy::from_path_iter(path)
            .map_or_default(|iter| iter.filter_map(Result::ok).collect());
        Self::from_lookup(|name| vars.get(name).cloned())
    }

    /// Builds the table from a variable lookup; empty values count as unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let get = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());
        let clients = ClientKey::ALL
            .into_iter()
            .filter_map(|key| {
                let client_id = get(key.id_var())?;
                let client_secret = key.secret_var().and_then(get).map(Secret::new);
                Some((
                    key,
                    ClientCredentials {
                        client_id,
                        client_secret,
                    },
                ))
            })
            .collect();
        Self { clients }
    }
    // ANCHOR_END: load

    /// The registration for `key`.
    ///
    /// # Errors
    /// `NotConfigured` when this build has no client ID for it.
    pub fn get(&self, key: ClientKey) -> Result<&ClientCredentials, OAuthError> {
        self.clients.get(&key).ok_or(OAuthError::NotConfigured {
            issuer: key.issuer(),
        })
    }

    /// Whether the UI may show this provider's sign-in button.
    #[must_use]
    pub fn is_configured(&self, key: ClientKey) -> bool {
        self.clients.contains_key(&key)
    }
}

/// Values set at compile time (release builds get them from CI secrets).
fn baked(name: &str) -> Option<String> {
    let value = match name {
        "MRV_GOOGLE_CLIENT_ID" => option_env!("MRV_GOOGLE_CLIENT_ID"),
        "MRV_GOOGLE_CLIENT_SECRET" => option_env!("MRV_GOOGLE_CLIENT_SECRET"),
        "MRV_MICROSOFT_CLIENT_ID" => option_env!("MRV_MICROSOFT_CLIENT_ID"),
        _ => None,
    };
    value.map(str::to_owned)
}

#[cfg(test)]
#[path = "client_ids_tests.rs"]
mod tests;
