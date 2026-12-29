//! The mrvmail database: one SQLite file for all metadata (decision 0003).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod blobs;
mod db;
mod error;
mod read_pool;
mod repos;
mod store;
mod writer;

pub use blobs::{BadBlobHash, BlobHash, BlobStore, BlobWriter, Finished, PendingBlob, path_for};
pub use db::open_database;
pub use error::StoreError;
pub use read_pool::{READERS, ReadPool, compare_locale, register_locale_collation};
pub use repos::accounts::{
    AccountKind, AccountRow, IdentityRow, IdentityUpdate, NewAccount, NewIdentity, NewServer,
    ServerAddress, ServerRow, ServerUpdate, count_credential_users, delete_account,
    find_local_account, find_servers_at, get_identity, get_server, insert_account, insert_identity,
    insert_server, list_accounts, list_identities, list_servers, rename_account,
    set_credential_ref, update_identity, update_server,
};
pub use repos::attachments::{
    BodySummaryRow, NewAttachment, StoredAttachment, attachment_by_id, attachments_of,
    count_missing_snippets, messages_missing_snippet, save_body_summary, set_snippet,
};
pub use repos::folders::{
    NewFolder, NewRemoteFolder, RemoteFolderPatch, RemoteFolderRow, SUBSCRIBED_PROPERTY,
    delete_folder, find_folder, folder_tree, get_folder_property, insert_folder,
    insert_remote_folder, list_remote_folders, recount_folder, set_folder_counts,
    set_folder_property, set_folder_sort_order, update_remote_folder,
};
pub use repos::messages::{
    BodyLocation, BodyState, BodyTarget, Location, NewMessage, apply_server_flags, body_state_from,
    body_target, delete_messages, insert_location, insert_message, insert_references,
    message_ids_in_folder_with_blob, orphaned_messages, replace_keywords, set_message_body,
};
pub use repos::remote_content::{
    RemoteAction, RemotePermission, list_permissions, permission, remove_permission, set_permission,
};
pub use repos::settings::{
    SettingScope, delete_scope, delete_setting, get_setting, list_settings, set_setting,
};
pub use repos::sync_state::{
    FolderSyncState, HeaderOnlyRow, LocationFlags, clear_sync_state, flags_by_uid, get_sync_state,
    headers_missing_snippet, headers_without_body, known_uids, record_sync_error,
    remove_all_locations, remove_uids, set_location_modseq, uid_count, upsert_sync_state,
};
pub use repos::tags::{default_tag_label, ensure_tag, tag_message};
pub use repos::threads::{NewThread, delete_thread, insert_thread, update_thread_stats};
pub use store::{BLOBS_DIR, Store};
pub use writer::{WriterHandle, spawn_writer};
