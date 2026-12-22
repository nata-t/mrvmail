use serde_json::json;

use super::*;
use crate::settings::{AccountSettings, DeleteModel, IdentitySettingKey, IdentitySettings};

#[test]
fn every_default_is_a_valid_value_of_its_key() {
    for key in AccountSettingKey::ALL {
        assert!(key.kind().accepts(&key.default_value()), "{key:?}");
        assert_eq!(AccountSettingKey::parse(key.as_str()), Some(key));
    }
    for key in IdentitySettingKey::ALL {
        assert!(key.kind().accepts(&key.default_value()), "{key:?}");
        assert_eq!(IdentitySettingKey::parse(key.as_str()), Some(key));
    }
}

#[test]
fn keys_serialize_as_their_setting_names() {
    let key = serde_json::to_value(AccountSettingKey::CheckEveryMinutes).unwrap();
    assert_eq!(key, json!("server.check_every_minutes"));
    let key: IdentitySettingKey = serde_json::from_value(json!("copies.bcc_list")).unwrap();
    assert_eq!(key, IdentitySettingKey::BccList);
    assert_eq!(AccountSettingKey::parse("server.unknown"), None);
}

#[test]
fn unset_account_settings_follow_thunderbird() {
    let settings = AccountSettings::from_stored(&[]);
    assert!(settings.check_on_startup && settings.use_idle && settings.use_subscription);
    assert_eq!(settings.check_every_minutes, 10);
    assert_eq!(settings.delete_model, DeleteModel::MoveToTrash);
    assert_eq!(settings.trash_folder, "Trash");
    assert_eq!(settings.max_connections, 5);
    assert!(!settings.cleanup_inbox_on_exit && !settings.empty_trash_on_exit);
}

#[test]
fn stored_values_win_and_bad_ones_are_ignored() {
    let stored = vec![
        ("server.check_every_minutes".to_owned(), "5".to_owned()),
        (
            "imap.delete_model".to_owned(),
            r#""mark_deleted""#.to_owned(),
        ),
        ("imap.max_connections".to_owned(), "99".to_owned()),
        ("imap.use_idle".to_owned(), "{not json".to_owned()),
    ];
    let settings = AccountSettings::from_stored(&stored);
    assert_eq!(settings.check_every_minutes, 5);
    assert_eq!(settings.delete_model, DeleteModel::MarkDeleted);
    assert_eq!(settings.max_connections, 5);
    assert!(settings.use_idle);
}

#[test]
fn unset_identity_settings_follow_thunderbird() {
    let settings = IdentitySettings::from_stored(&[]);
    assert!(settings.fcc_enabled && settings.archive_enabled);
    assert!(!settings.fcc_reply_follows_parent && !settings.bcc_self);
    assert_eq!(settings.fcc_folder, None);
    assert_eq!(
        (settings.bcc_list.as_str(), settings.cc_list.as_str()),
        ("", "")
    );
}

#[test]
fn value_kinds_check_type_and_range() {
    let minutes = AccountSettingKey::CheckEveryMinutes.kind();
    assert!(minutes.accepts(&json!(1)) && !minutes.accepts(&json!(0)));
    assert!(!minutes.accepts(&json!("5")));
    let folder = IdentitySettingKey::FccFolder.kind();
    assert!(folder.accepts(&json!(null)) && folder.accepts(&json!("Sent")));
    assert!(!folder.accepts(&json!("")));
    assert!(
        !AccountSettingKey::DeleteModel
            .kind()
            .accepts(&json!("shred"))
    );
}
