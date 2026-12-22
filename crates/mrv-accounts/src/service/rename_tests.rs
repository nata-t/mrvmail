use mrv_store::{NewAccount as AccountInsert, insert_account};

use super::*;
use crate::service::shared_tests::{Harness, account, harness};

async fn name_of(h: &Harness, id: AccountId) -> String {
    let accounts = h.service.list_accounts().await.unwrap();
    let found = accounts.into_iter().find(|a| a.id == id).unwrap();
    found.display_name
}

#[tokio::test]
async fn a_name_is_trimmed_and_saved() {
    let h = harness();
    let id = account(&h, "ann").await;
    let before = h.events.count();
    h.service.rename_account(id, "  Work  ").await.unwrap();
    assert_eq!(name_of(&h, id).await, "Work");
    assert_eq!(h.events.count(), before + 1);
}

#[tokio::test]
async fn an_empty_name_goes_back_to_the_address() {
    let h = harness();
    let id = account(&h, "ann").await;
    h.service.rename_account(id, "Work").await.unwrap();
    h.service.rename_account(id, "   ").await.unwrap();
    assert_eq!(name_of(&h, id).await, "ann@example.test");
}

#[tokio::test]
async fn local_folders_can_be_renamed_and_reset() {
    let h = harness();
    let local = h
        .store
        .writer()
        .write(|tx| {
            let row = AccountInsert {
                kind: AccountKind::Local,
                display_name: "Local Folders",
                email: None,
                created_at: 0,
            };
            insert_account(tx, &row)
        })
        .await
        .unwrap();
    h.service
        .rename_account(local, "On this computer")
        .await
        .unwrap();
    assert_eq!(name_of(&h, local).await, "On this computer");
    h.service.rename_account(local, "").await.unwrap();
    assert_eq!(name_of(&h, local).await, "Local Folders");
}

#[tokio::test]
async fn a_long_name_or_a_missing_account_is_refused() {
    let h = harness();
    let id = account(&h, "ann").await;
    let before = h.events.count();
    let long = "x".repeat(MAX_ACCOUNT_NAME + 1);
    let result = h.service.rename_account(id, &long).await;
    assert!(matches!(
        result,
        Err(AccountsError::NameTooLong(MAX_ACCOUNT_NAME))
    ));
    let fits = "é".repeat(MAX_ACCOUNT_NAME);
    h.service.rename_account(id, &fits).await.unwrap();
    let result = h.service.rename_account(AccountId(99), "Work").await;
    assert!(matches!(result, Err(AccountsError::UnknownAccount(_))));
    let result = h.service.rename_account(AccountId(99), "").await;
    assert!(matches!(result, Err(AccountsError::UnknownAccount(_))));
    assert_eq!(h.events.count(), before + 1);
}
