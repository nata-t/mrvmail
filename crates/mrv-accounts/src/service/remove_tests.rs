use mrv_store::{NewAccount as AccountInsert, insert_account, list_settings, set_setting};
use mrv_types::{IdentityId, ServerRole};
use serde_json::json;

use super::*;
use crate::service::shared_tests::{Harness, account, harness, server_of};
use crate::{AccountSettingKey, IdentitySettingKey};

const REMOVE_PASSWORDS: RemoveOptions = RemoveOptions {
    remove_credentials: true,
};

async fn settings_in(h: &Harness, scope: SettingScope) -> usize {
    h.store
        .readers()
        .read(move |c| list_settings(c, &scope))
        .await
        .unwrap()
        .len()
}

async fn first_identity(h: &Harness, id: AccountId) -> IdentityId {
    h.service.account_details(id).await.unwrap().identities[0].id
}

#[tokio::test]
async fn removing_an_account_removes_its_rows_settings_and_passwords() {
    let h = harness();
    let id = account(&h, "ann").await;
    let identity = first_identity(&h, id).await;
    let minutes = AccountSettingKey::CheckEveryMinutes;
    h.service
        .set_account_setting(id, minutes, json!(5))
        .await
        .unwrap();
    let bcc = IdentitySettingKey::BccSelf;
    h.service
        .set_identity_setting(identity, bcc, json!(true))
        .await
        .unwrap();
    let before = h.events.count();
    h.service
        .remove_account(id, REMOVE_PASSWORDS)
        .await
        .unwrap();
    assert_eq!(h.service.list_accounts().await.unwrap(), []);
    assert_eq!(settings_in(&h, SettingScope::Account(id)).await, 0);
    assert_eq!(settings_in(&h, SettingScope::Identity(identity)).await, 0);
    assert!(h.keychain.is_empty());
    assert_eq!(h.events.count(), before + 1);
}

#[tokio::test]
async fn a_password_another_server_uses_stays() {
    let h = harness();
    let first = account(&h, "ann").await;
    // A second account signing in to the same servers as the same user
    // shares both keychain entries.
    let second = account(&h, "ann").await;
    h.service
        .remove_account(first, REMOVE_PASSWORDS)
        .await
        .unwrap();
    assert_eq!(h.keychain.len(), 2);
    let server = server_of(&h, second, ServerRole::Incoming).await;
    assert!(h.service.password_for(server).await.unwrap().is_some());
    h.service
        .remove_account(second, REMOVE_PASSWORDS)
        .await
        .unwrap();
    assert!(h.keychain.is_empty());
}

#[tokio::test]
async fn passwords_stay_unless_asked() {
    let h = harness();
    let id = account(&h, "ann").await;
    h.service
        .remove_account(id, RemoveOptions::default())
        .await
        .unwrap();
    assert_eq!(h.service.list_accounts().await.unwrap(), []);
    assert_eq!(h.keychain.len(), 2);
}

#[tokio::test]
async fn local_folders_and_unknown_accounts_are_refused() {
    let h = harness();
    let local = h
        .store
        .writer()
        .write(|tx| {
            let local = insert_account(
                tx,
                &AccountInsert {
                    kind: AccountKind::Local,
                    display_name: "Local Folders",
                    email: None,
                    created_at: 0,
                },
            )?;
            set_setting(tx, &SettingScope::Account(local), "ui.color", "1")?;
            Ok(local)
        })
        .await
        .unwrap();
    let result = h.service.remove_account(local, REMOVE_PASSWORDS).await;
    assert!(matches!(result, Err(AccountsError::LocalFoldersStay)));
    assert_eq!(settings_in(&h, SettingScope::Account(local)).await, 1);
    let result = h
        .service
        .remove_account(AccountId(99), REMOVE_PASSWORDS)
        .await;
    assert!(matches!(result, Err(AccountsError::UnknownAccount(_))));
    assert_eq!(h.events.count(), 0);
}

#[tokio::test]
async fn removing_keeps_other_accounts_settings() {
    let h = harness();
    let first = account(&h, "ann").await;
    let second = account(&h, "bob").await;
    let minutes = AccountSettingKey::CheckEveryMinutes;
    h.service
        .set_account_setting(second, minutes, json!(30))
        .await
        .unwrap();
    h.service
        .remove_account(first, REMOVE_PASSWORDS)
        .await
        .unwrap();
    let details = h.service.account_details(second).await.unwrap();
    assert_eq!(details.settings.check_every_minutes, 30);
    assert_eq!(h.keychain.len(), 2);
}
