//! Which access tokens are valid, and for which scopes. The fake IMAP and
//! SMTP servers check logins against it (`OAuth2TestUtils.validateToken`,
//! `revokeToken`).
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Shared between the authorization server and the mail servers; clones
/// share one table.
#[derive(Clone, Debug, Default)]
pub struct TokenRegistry {
    tokens: Arc<Mutex<HashMap<String, Vec<String>>>>,
}

impl TokenRegistry {
    /// Makes `token` valid for the space-separated `scope`.
    pub fn grant(&self, token: &str, scope: &str) {
        let scopes = scope.split_whitespace().map(str::to_owned).collect();
        self.lock().insert(token.to_owned(), scopes);
    }

    /// Whether `token` is valid and was granted `scope`.
    #[must_use]
    pub fn validate_token(&self, token: &str, scope: &str) -> bool {
        self.lock()
            .get(token)
            .is_some_and(|scopes| scopes.iter().any(|granted| granted == scope))
    }

    /// Makes `token` invalid.
    pub fn revoke_token(&self, token: &str) {
        self.lock().remove(token);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<String>>> {
        self.tokens.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_valid_for_their_scopes_until_revoked() {
        let registry = TokenRegistry::default();
        registry.grant("t1", "a b");
        assert!(registry.validate_token("t1", "b"));
        assert!(!registry.validate_token("t1", "c"));
        assert!(!registry.validate_token("t2", "a"));
        registry.clone().revoke_token("t1");
        assert!(!registry.validate_token("t1", "a"));
    }
}
