use std::sync::Arc;

use mrv_store::Store;
use mrv_types::AccountId;

use super::*;
use crate::MemoryStore;

struct Harness {
    _dir: tempfile::TempDir,
    keychain: Arc<MemoryStore>,
    tokens: TokenStore,
}

fn harness() -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    let keychain = Arc::new(MemoryStore::new());
    let tokens = TokenStore::new(store, keychain.clone());
    Harness {
        _dir: dir,
        keychain,
        tokens,
    }
}

fn key(account: i64, username: &str) -> GrantKey {
    GrantKey {
        account: AccountId(account),
        issuer: "test.test".into(),
        username: username.into(),
    }
}

fn secret(text: &str) -> Secret {
    Secret::new(text.into())
}

fn token_of(grant: Option<StoredGrant>) -> Option<String> {
    grant.map(|grant| grant.refresh_token.expose().to_owned())
}

#[test]
fn the_keychain_name_is_the_oauth_origin_and_user() {
    let entry = key(1, "romeo@foo.invalid").credential_key();
    assert_eq!(entry.as_ref_str(), "oauth://test.test/romeo@foo.invalid");
    assert_eq!(entry.service, "mrvmail");
}

/// The refresh token `load` finds for `user` in `account`, if any.
async fn loaded(h: &Harness, (account, user): (i64, &str), required: &str) -> Option<String> {
    let (key, required) = (key(account, user), ScopeSet::parse(required));
    token_of(h.tokens.load(&key, &required).await.unwrap())
}

// Ported from test_oAuth2Module.js testGetRefreshToken: a token is found
// only for the same user, and only when its scope covers the required one.
#[tokio::test]
async fn test_get_refresh_token() {
    let h = harness();
    let all = ScopeSet::parse("test_mail test_addressbook test_calendar");
    let juliet = key(1, "juliet@bar.invalid");
    h.tokens
        .save(&juliet, Some(&secret("juliet")), &all)
        .await
        .unwrap();
    let oscar = key(2, "oscar@bar.invalid");
    let calendar = ScopeSet::parse("test_calendar");
    h.tokens
        .save(&oscar, Some(&secret("oscar")), &calendar)
        .await
        .unwrap();
    let found = loaded(&h, (1, "juliet@bar.invalid"), "test_mail").await;
    assert_eq!(found.as_deref(), Some("juliet"));
    // Oscar's token doesn't cover mail.
    assert_eq!(
        loaded(&h, (2, "oscar@bar.invalid"), "test_mail").await,
        None
    );
    // Another user has no keychain entry.
    assert_eq!(
        loaded(&h, (1, "charlie@bar.invalid"), "test_mail").await,
        None
    );
    // Nothing stored at all.
    assert_eq!(loaded(&h, (3, "mike@bar.invalid"), "test_mail").await, None);
}

// Ported from testSetRefreshToken: a rotated token overwrites the old one
// and no second entry appears.
#[tokio::test]
async fn test_set_refresh_token() {
    let h = harness();
    let scope = ScopeSet::parse("test_scope");
    let romeo = key(1, "romeo@foo.invalid");
    h.tokens
        .save(&romeo, Some(&secret("romeo")), &scope)
        .await
        .unwrap();
    h.tokens
        .save(&romeo, Some(&secret("romeo_1")), &scope)
        .await
        .unwrap();
    let grant = h.tokens.load(&romeo, &scope).await.unwrap().unwrap();
    assert_eq!(grant.refresh_token.expose(), "romeo_1");
    assert_eq!(grant.scope.to_string(), "test_scope");
    assert_eq!(h.keychain.len(), 1);
}

// Ported from testSetRefreshTokenWithNewScope: a wider grant widens the
// stored scope, and a refresh that doesn't rotate keeps it wide.
#[tokio::test]
async fn test_set_refresh_token_with_new_scope() {
    let h = harness();
    let victor = key(1, "victor@foo.invalid");
    h.tokens
        .save(
            &victor,
            Some(&secret("victor")),
            &ScopeSet::parse("test_scope"),
        )
        .await
        .unwrap();
    let wider = ScopeSet::parse("test_other_scope test_scope");
    h.tokens
        .save(&victor, Some(&secret("victor_1")), &wider)
        .await
        .unwrap();
    let grant = h
        .tokens
        .load(&victor, &ScopeSet::parse("test_scope"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(grant.scope.to_string(), "test_other_scope test_scope");
    assert_eq!(grant.refresh_token.expose(), "victor_1");
    h.tokens
        .save(&victor, None, &ScopeSet::parse("test_scope"))
        .await
        .unwrap();
    let grant = h.tokens.load(&victor, &wider).await.unwrap().unwrap();
    assert_eq!(grant.refresh_token.expose(), "victor_1");
    assert_eq!(h.keychain.len(), 1);
}

#[tokio::test]
async fn imap_and_smtp_share_one_grant() {
    let h = harness();
    let both = ScopeSet::parse("imap_scope smtp_scope");
    let user = key(1, "ann@example.com");
    h.tokens
        .save(&user, Some(&secret("rt")), &both)
        .await
        .unwrap();
    for required in ["imap_scope", "smtp_scope"] {
        let grant = h
            .tokens
            .load(&user, &ScopeSet::parse(required))
            .await
            .unwrap();
        assert_eq!(token_of(grant).as_deref(), Some("rt"));
    }
}

#[tokio::test]
async fn clearing_removes_the_token_and_the_scope() {
    let h = harness();
    let scope = ScopeSet::parse("s");
    let user = key(1, "ann@example.com");
    h.tokens
        .save(&user, Some(&secret("rt")), &scope)
        .await
        .unwrap();
    h.tokens.clear(&user).await.unwrap();
    assert_eq!(h.keychain.len(), 0);
    assert!(
        h.tokens
            .load(&user, &ScopeSet::default())
            .await
            .unwrap()
            .is_none()
    );
    // Clearing twice is fine.
    h.tokens.clear(&user).await.unwrap();
}
