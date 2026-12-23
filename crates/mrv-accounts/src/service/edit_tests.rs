use mrv_net::testing::MapDialer;
use mrv_store::{SettingScope, get_server, get_setting, list_settings, set_setting};
use mrv_types::{AccountId, Protocol, ServerRole};
use serde_json::json;

use super::*;
use crate::service::shared_tests::{Harness, PASSWORD, account, fakes, harness, server_of};
use crate::{AccountSettingKey, CredentialStore, IdentityPatch, VerifyError};

fn patch(server_id: ServerId, host: &str, port: u16, username: &str) -> ServerPatch {
    ServerPatch {
        server_id,
        host: host.into(),
        port,
        security: Security::None,
        auth: AuthMethod::Password,
        username: username.into(),
    }
}

async fn row(h: &Harness, id: ServerId) -> ServerRow {
    h.store
        .readers()
        .read(move |c| get_server(c, id))
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn a_new_port_is_checked_with_the_saved_password_then_saved() {
    let h = harness();
    let id = account(&h, "ann").await;
    let server = server_of(&h, id, ServerRole::Incoming).await;
    let (imap, _smtp, dialer) = fakes("imap.example.test", "ann@example.test").await;
    let before = h.events.count();
    let new = patch(server, "imap.example.test", 1143, "ann@example.test");
    h.service.update_server(&dialer, new).await.unwrap();
    assert!(!imap.commands().is_empty(), "it signed in first");
    let saved = row(&h, server).await;
    assert_eq!(saved.port, 1143);
    let key = CredentialKey::for_server(
        Protocol::Imap,
        "ann@example.test",
        "imap.example.test",
        1143,
    );
    assert_eq!(saved.credential_ref.as_deref(), Some(key.as_ref_str()));
    assert_eq!(h.keychain.get(&key).unwrap().unwrap().expose(), PASSWORD);
    // The old entry (port 143) had no other user, so it went: two entries remain.
    assert_eq!(h.keychain.len(), 2);
    assert_eq!(h.events.count(), before + 1);
}

#[tokio::test]
async fn a_refused_sign_in_keeps_the_old_values() {
    let h = harness();
    let id = account(&h, "ann").await;
    let server = server_of(&h, id, ServerRole::Incoming).await;
    let (_imap, _smtp, dialer) = fakes("imap.example.test", "someone-else").await;
    let new = patch(server, "imap.example.test", 1143, "ann@example.test");
    let result = h.service.update_server(&dialer, new).await;
    let Err(AccountsError::Verify(failure)) = result else {
        panic!("expected a verify failure, got {result:?}");
    };
    assert!(matches!(failure.error, VerifyError::AuthFailed));
    assert_eq!(row(&h, server).await.port, 143);
    assert_eq!(h.keychain.len(), 2);
}

#[tokio::test]
async fn unchanged_fields_save_without_signing_in() {
    let h = harness();
    let id = account(&h, "ann").await;
    let server = server_of(&h, id, ServerRole::Outgoing).await;
    let same = patch(server, "SMTP.example.test", 587, " ann@example.test ");
    h.service
        .update_server(MapDialer::new(), same)
        .await
        .unwrap();
    assert_eq!(row(&h, server).await.host, "smtp.example.test");
}

#[tokio::test]
async fn a_bad_host_or_a_missing_password_is_refused() {
    let h = harness();
    let id = account(&h, "ann").await;
    let server = server_of(&h, id, ServerRole::Incoming).await;
    let bad = patch(server, "imap example", 143, "ann@example.test");
    let result = h.service.update_server(MapDialer::new(), bad).await;
    assert!(matches!(result, Err(AccountsError::IncompleteConfig)));
    h.store
        .writer()
        .write(move |tx| mrv_store::set_credential_ref(tx, server, None))
        .await
        .unwrap();
    let moved = patch(server, "imap.example.test", 1143, "ann@example.test");
    let result = h.service.update_server(MapDialer::new(), moved).await;
    assert!(matches!(result, Err(AccountsError::NoPassword(s)) if s == server));
}

#[tokio::test]
async fn a_new_host_drops_the_old_hosts_certificate() {
    let h = harness();
    let id = account(&h, "ann").await;
    let server = server_of(&h, id, ServerRole::Incoming).await;
    let scope = SettingScope::Account(id);
    let pin = r#""AB:CD""#;
    h.store
        .writer()
        .write(move |tx| set_setting(tx, &scope, "tls.incoming.pinned_sha256", pin))
        .await
        .unwrap();
    let (_imap, _smtp, dialer) = fakes("mail.example.test", "ann@example.test").await;
    let new = patch(server, "mail.example.test", 143, "ann@example.test");
    h.service.update_server(&dialer, new).await.unwrap();
    let left = h
        .store
        .readers()
        .read(move |c| get_setting(c, &scope, "tls.incoming.pinned_sha256"))
        .await
        .unwrap();
    assert_eq!(left, None);
}

#[tokio::test]
async fn settings_keep_only_changed_values() {
    let h = harness();
    let id = account(&h, "ann").await;
    let key = AccountSettingKey::CheckEveryMinutes;
    h.service
        .set_account_setting(id, key, json!(5))
        .await
        .unwrap();
    let details = h.service.account_details(id).await.unwrap();
    assert_eq!(details.settings.check_every_minutes, 5);
    h.service
        .set_account_setting(id, key, json!(10))
        .await
        .unwrap();
    let scope = SettingScope::Account(id);
    let stored = h
        .store
        .readers()
        .read(move |c| list_settings(c, &scope))
        .await
        .unwrap();
    assert_eq!(stored, []);
    let bad = h.service.set_account_setting(id, key, json!(0)).await;
    assert!(matches!(
        bad,
        Err(AccountsError::InvalidSetting("server.check_every_minutes"))
    ));
    let missing = h
        .service
        .set_account_setting(AccountId(99), key, json!(5))
        .await;
    assert!(matches!(missing, Err(AccountsError::UnknownAccount(_))));
}

#[tokio::test]
async fn an_identity_edit_checks_its_addresses() {
    let h = harness();
    let id = account(&h, "ann").await;
    let identity = h.service.account_details(id).await.unwrap().identities[0].id;
    let edit = |email: &str, reply_to: &str| IdentityPatch {
        identity_id: identity,
        name: "Ann Smith".into(),
        email: email.into(),
        reply_to: reply_to.into(),
        organization: String::new(),
    };
    let bad = h.service.update_identity(edit("ann", "")).await;
    assert!(matches!(bad, Err(AccountsError::InvalidAddress(_))));
    let bad = h
        .service
        .update_identity(edit("ann@new.test", "nobody"))
        .await;
    assert!(matches!(bad, Err(AccountsError::InvalidAddress(_))));
    h.service
        .update_identity(edit("ann@new.test", ""))
        .await
        .unwrap();
    let details = h.service.account_details(id).await.unwrap();
    assert_eq!(details.email.as_deref(), Some("ann@new.test"));
    assert_eq!(details.identities[0].name, "Ann Smith");
}
