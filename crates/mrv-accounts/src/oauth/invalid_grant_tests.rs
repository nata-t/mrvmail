//! A refused grant (`invalid_grant`): the fake server revokes it.
use std::sync::Arc;

use mrv_testkit::fake_oauth::FakeOAuthOptions;
use mrv_types::{AccountId, CancelToken};

use super::*;
use crate::oauth::harness_tests::{HOUR, SCOPE, grant_key, harness, jump, refreshes};
use crate::oauth::spawn_refresher;

#[tokio::test]
async fn invalid_grant_forgets_the_grant_and_marks_the_account() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.server.revoke_grants();
    let result = h.manager.access_token().await;
    assert!(
        matches!(result, Err(OAuthError::InvalidGrant)),
        "{result:?}"
    );
    let stored = h
        .store
        .load(&grant_key(), &ScopeSet::default())
        .await
        .unwrap();
    assert!(stored.is_none(), "the refused token is deleted");
    assert!(h.store.needs_auth(AccountId(1)).await.unwrap());
    assert_eq!(h.events.accounts(), [AccountId(1)]);
}

#[tokio::test]
async fn invalid_grant_is_announced_exactly_once() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.server.revoke_grants();
    let calls: Vec<_> = (0..5)
        .map(|_| {
            let manager = Arc::clone(&h.manager);
            tokio::spawn(async move { manager.access_token().await })
        })
        .collect();
    for call in calls {
        assert!(call.await.unwrap().is_err());
    }
    assert!(matches!(
        h.manager.access_token().await,
        Err(OAuthError::NoGrant)
    ));
    assert_eq!(h.events.accounts().len(), 1);
    assert_eq!(refreshes(&h), 1, "only the first caller asks the server");
}

#[tokio::test]
async fn invalid_grant_during_a_background_refresh_is_announced_once() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.manager.access_token().await.unwrap();
    h.server.revoke_grants();
    let cancel = CancelToken::new();
    let task = spawn_refresher(h.manager.clone(), cancel.clone());
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    jump(HOUR).await;
    for _ in 0..200 {
        if !h.events.accounts().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    jump(HOUR).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(h.events.accounts(), [AccountId(1)]);
    cancel.cancel();
    task.await.unwrap();
}

#[tokio::test]
async fn invalid_grant_is_cleared_by_a_new_sign_in() {
    let h = harness(FakeOAuthOptions::default()).await;
    h.server.revoke_grants();
    let _ = h.manager.access_token().await;
    let tokens = TokenSet {
        access_token: Secret::new("new-access".into()),
        refresh_token: Some(Secret::new(h.server.grant(SCOPE))),
        expires_in: Some(3600),
        scope: ScopeSet::parse(SCOPE),
    };
    h.manager.adopt(tokens).await.unwrap();
    assert!(!h.store.needs_auth(AccountId(1)).await.unwrap());
    h.manager.invalidate_access_token().await;
    assert!(
        h.manager.access_token().await.is_ok(),
        "the new grant refreshes"
    );
}
