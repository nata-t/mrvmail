use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use super::{CredentialError, CredentialKey, CredentialStore, Secret};

/// A keychain in memory, for tests. It forgets everything when dropped.
#[derive(Default)]
pub struct MemoryStore {
    entries: Mutex<HashMap<CredentialKey, Secret>>,
}

impl MemoryStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// How many entries are stored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<CredentialKey, Secret>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CredentialStore for MemoryStore {
    fn get(&self, key: &CredentialKey) -> Result<Option<Secret>, CredentialError> {
        Ok(self.lock().get(key).cloned())
    }

    fn set(&self, key: &CredentialKey, secret: &Secret) -> Result<(), CredentialError> {
        self.lock().insert(key.clone(), secret.clone());
        Ok(())
    }

    fn delete(&self, key: &CredentialKey) -> Result<bool, CredentialError> {
        Ok(self.lock().remove(key).is_some())
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::Protocol;

    use super::*;

    fn key(user: &str) -> CredentialKey {
        CredentialKey::for_server(Protocol::Imap, user, "imap.example.com", 993)
    }

    #[test]
    fn set_get_and_replace() {
        let store = MemoryStore::new();
        assert_eq!(store.get(&key("ann")).unwrap(), None);
        store.set(&key("ann"), &Secret::new("one".into())).unwrap();
        store.set(&key("ann"), &Secret::new("two".into())).unwrap();
        assert_eq!(store.get(&key("ann")).unwrap().unwrap().expose(), "two");
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn delete_says_whether_there_was_an_entry() {
        let store = MemoryStore::new();
        store.set(&key("ann"), &Secret::new("pw".into())).unwrap();
        assert!(!store.delete(&key("bo")).unwrap());
        assert!(store.delete(&key("ann")).unwrap());
        assert!(store.is_empty());
    }
}
