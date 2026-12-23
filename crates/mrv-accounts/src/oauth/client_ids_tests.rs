use std::collections::HashMap;

use super::*;

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |name| map.get(name).cloned()
}

#[test]
fn reads_both_registrations() {
    let ids = ClientIds::from_lookup(lookup(&[
        ("MRV_GOOGLE_CLIENT_ID", "g-id"),
        ("MRV_GOOGLE_CLIENT_SECRET", "g-secret"),
        ("MRV_MICROSOFT_CLIENT_ID", "ms-id"),
    ]));
    let google = ids.get(ClientKey::Google).unwrap();
    assert_eq!(google.client_id, "g-id");
    assert_eq!(google.client_secret.as_ref().unwrap().expose(), "g-secret");
    let microsoft = ids.get(ClientKey::Microsoft).unwrap();
    assert_eq!(microsoft.client_id, "ms-id");
    assert!(microsoft.client_secret.is_none());
}

#[test]
fn a_missing_id_is_not_configured() {
    let ids = ClientIds::from_lookup(lookup(&[("MRV_GOOGLE_CLIENT_ID", "g-id")]));
    assert!(ids.is_configured(ClientKey::Google));
    assert!(!ids.is_configured(ClientKey::Microsoft));
    let err = ids.get(ClientKey::Microsoft).unwrap_err();
    assert!(matches!(
        err,
        OAuthError::NotConfigured {
            issuer: "login.microsoftonline.com"
        }
    ));
}

#[test]
fn empty_values_count_as_unset() {
    let ids = ClientIds::from_lookup(lookup(&[
        ("MRV_GOOGLE_CLIENT_ID", "g-id"),
        ("MRV_GOOGLE_CLIENT_SECRET", ""),
        ("MRV_MICROSOFT_CLIENT_ID", "  "),
    ]));
    assert!(ids.get(ClientKey::Google).unwrap().client_secret.is_none());
    assert!(!ids.is_configured(ClientKey::Microsoft));
}

#[test]
fn reads_a_dotenv_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env.local");
    std::fs::write(
        &path,
        "# comment\nMRV_GOOGLE_CLIENT_ID=g-id\nMRV_MICROSOFT_CLIENT_ID=\n",
    )
    .unwrap();
    let ids = ClientIds::from_env_file(&path);
    assert_eq!(ids.get(ClientKey::Google).unwrap().client_id, "g-id");
    assert!(!ids.is_configured(ClientKey::Microsoft));
}

#[test]
fn a_missing_file_gives_no_ids() {
    let ids = ClientIds::from_env_file(std::path::Path::new("/nonexistent/.env.local"));
    assert!(!ids.is_configured(ClientKey::Google));
}

#[test]
fn the_secret_never_prints() {
    let ids = ClientIds::from_lookup(lookup(&[
        ("MRV_GOOGLE_CLIENT_ID", "g-id"),
        ("MRV_GOOGLE_CLIENT_SECRET", "g-secret"),
    ]));
    assert!(!format!("{ids:?}").contains("g-secret"));
}
