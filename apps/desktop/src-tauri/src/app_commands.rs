// Included by build.rs (Tauri's ACL) and by the crate (tests), so the two
// can't drift. A test checks it against bindings.ts and the capabilities.

/// Every app command. Declaring them makes Tauri require a grant for each
/// in a window's capability: the main window has them all
/// (`capabilities/default.json`), a reader window only the reader's
/// (`capabilities/reader-window.json`).
pub const APP_COMMANDS: &[&str] = &[
    "core_info",
    "settings_get",
    "settings_set",
    "list_folders",
    "open_view",
    "update_view",
    "set_thread_expanded",
    "set_all_threads_expanded",
    "view_window",
    "view_count",
    "close_view",
    "get_message",
    "get_thread",
    "allow_remote_content",
    "list_remote_permissions",
    "remove_remote_permission",
    "open_attachment",
    "save_attachment",
    "save_all_attachments",
    "open_reader_window",
    "start_import",
    "cancel_job",
    "list_jobs",
    "accounts_list",
    "account_setup_start",
    "account_setup_cancel",
    "account_setup_config",
    "account_setup_retest",
    "account_setup_verify",
    "account_setup_trust_certificate",
    "account_setup_finish",
    "account_details",
    "account_update_server",
    "account_update_identity",
    "account_setting_set",
    "identity_setting_set",
    "account_set_password",
    "account_remove",
    "account_rename",
];
