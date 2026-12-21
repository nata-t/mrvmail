//! Talks to the real Secret Service. Ignored by default: run it on a desktop
//! session with `cargo nextest run -p mrv-accounts keyring_live --run-ignored only`.
#![allow(clippy::unwrap_used)]

use mrv_accounts::{CredentialKey, CredentialStore, KeyringStore, Secret};

#[test]
#[ignore = "needs a desktop session with a Secret Service"]
fn keyring_live_round_trip() {
    let store = KeyringStore::new();
    let user = format!(
        "imap://keyring-live-{}@test.invalid:993",
        std::process::id()
    );
    let key = CredentialKey::from_ref(&user);
    assert_eq!(store.get(&key).unwrap(), None);
    store.set(&key, &Secret::new("first".into())).unwrap();
    store.set(&key, &Secret::new("second".into())).unwrap();
    assert_eq!(store.get(&key).unwrap().unwrap().expose(), "second");
    assert!(store.delete(&key).unwrap());
    assert!(!store.delete(&key).unwrap());
    assert_eq!(store.get(&key).unwrap(), None);
}
