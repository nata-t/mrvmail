use std::sync::Arc;
use std::time::Duration;

use mrv_testkit::fake_oauth::FakeOAuthOptions;

use super::*;
use crate::oauth::harness_tests::{HOUR, SCOPE, grant_key, harness, jump, refreshes};

#[tokio::test]
async fn the_first_call_refreshes_and_later_calls_use_the_cache() {
    let h = harness(FakeOAuthOptions::default()).await;
    let first = h.manager.access_token().await.unwrap();
    assert!(h.server.registry().validate_token(first.0.expose(), SCOPE));
    let second = h.manager.access_token().await.unwrap();
    assert_eq!(first.0.expose(), second.0.expose());
    assert_eq!(refreshes(&h), 1);
}

#[tokio::test]
async fn a_token_counts_as_expired_30_seconds_early() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    jump(Duration::from_secs(3600 - 30 - 2)).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 1, "still outside the grace time");
    jump(Duration::from_secs(3)).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 2, "inside the grace time");
}

#[tokio::test]
async fn a_token_without_expiry_is_never_refreshed() {
    let options = FakeOAuthOptions {
        expires_in: None,
        ..FakeOAuthOptions::default()
    };
    let h = harness(options).await;
    h.manager.access_token().await.unwrap();
    jump(HOUR * 24 * 365).await;
    h.manager.access_token().await.unwrap();
    assert_eq!(refreshes(&h), 1);
    assert!(h.manager.expires_at().await.is_none());
}

#[tokio::test]
async fn concurrent_callers_share_one_refresh() {
    let h = harness(FakeOAuthOptions::default()).await;
    let calls: Vec<_> = (0..5)
        .map(|_| {
            let manager = Arc::clone(&h.manager);
            tokio::spawn(async move { manager.access_token().await.unwrap().0.expose().to_owned() })
        })
        .collect();
    let mut tokens = Vec::new();
    for call in calls {
        tokens.push(call.await.unwrap());
    }
    tokens.dedup();
    assert_eq!(tokens.len(), 1);
    assert_eq!(refreshes(&h), 1);
}

#[tokio::test]
async fn a_rotated_refresh_token_is_saved() {
    let options = FakeOAuthOptions {
        rotate_tokens: true,
        ..FakeOAuthOptions::default()
    };
    let h = harness(options).await;
    h.manager.access_token().await.unwrap();
    let stored = h
        .store
        .load(&grant_key(), &ScopeSet::parse(SCOPE))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        h.server.valid_refresh_tokens(),
        [stored.refresh_token.expose().to_owned()]
    );
}

#[tokio::test]
async fn an_invalidated_token_is_refreshed_on_the_next_call() {
    let h = harness(FakeOAuthOptions::default()).await;
    let first = h.manager.access_token().await.unwrap();
    h.manager.invalidate_access_token().await;
    let second = h.manager.access_token().await.unwrap();
    assert_ne!(first.0.expose(), second.0.expose());
    assert_eq!(refreshes(&h), 2);
}

#[tokio::test]
async fn no_stored_grant_means_sign_in_first() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.store.clear(&grant_key()).await.unwrap();
    assert!(matches!(
        h.manager.access_token().await,
        Err(OAuthError::NoGrant)
    ));
    assert_eq!(refreshes(&h), 0);
}

#[tokio::test]
async fn adopted_tokens_are_saved_and_used_without_a_refresh() {
    let h = harness(FakeOAuthOptions::default()).await;
    let tokens = TokenSet {
        access_token: Secret::new("from-sign-in".into()),
        refresh_token: Some(Secret::new("new-refresh".into())),
        expires_in: Some(3600),
        scope: ScopeSet::parse(SCOPE),
    };
    h.manager.adopt(tokens).await.unwrap();
    assert_eq!(
        h.manager.access_token().await.unwrap().0.expose(),
        "from-sign-in"
    );
    let stored = h
        .store
        .load(&grant_key(), &ScopeSet::parse(SCOPE))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.refresh_token.expose(), "new-refresh");
    assert_eq!(refreshes(&h), 0);
}
