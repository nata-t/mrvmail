use std::path::PathBuf;

use specta_typescript::Typescript;
use tauri_specta::{Builder, ErrorHandlingMode, collect_commands, collect_events};

/// Every command the webview may call, and every event it hears.
/// `bindings.ts` is generated from this.
// One line per command: the list outgrows the function limit, not its logic.
#[allow(clippy::too_many_lines)]
pub fn builder() -> Builder<tauri::Wry> {
    let builder = Builder::<tauri::Wry>::new()
        // Commands are listed by path: Tauri finds their generated helpers next to them.
        .commands(collect_commands![
            crate::features::app_info::commands::core_info,
            crate::features::settings::commands::settings_get,
            crate::features::settings::commands::settings_set,
            crate::features::mailbox::commands::list_folders,
            crate::features::folders::commands::folders_tree,
            crate::features::folders::commands::sync_refresh_folders,
            crate::features::sync::commands::sync_set_user_idle,
            crate::features::sync::commands::sync_status,
            crate::features::sync::commands::sync_now,
            crate::features::sync::commands::sync_now_all,
            crate::features::mailbox::commands::open_view,
            crate::features::mailbox::commands::update_view,
            crate::features::mailbox::commands::set_thread_expanded,
            crate::features::mailbox::commands::set_all_threads_expanded,
            crate::features::mailbox::commands::view_window,
            crate::features::mailbox::commands::view_count,
            crate::features::mailbox::commands::view_position,
            crate::features::mailbox::commands::close_view,
            crate::features::reader::commands::get_message,
            crate::features::reader::commands::get_thread,
            crate::features::reader::commands::allow_remote_content,
            crate::features::reader::commands::list_remote_permissions,
            crate::features::reader::commands::remove_remote_permission,
            crate::features::reader::attachments::open_attachment,
            crate::features::reader::attachments::save_attachment,
            crate::features::reader::attachments::save_all_attachments,
            crate::features::windows::commands::open_reader_window,
            crate::features::tray::close_to_tray::close_to_tray,
            crate::features::import::commands::start_import,
            crate::features::jobs::commands::cancel_job,
            crate::features::jobs::commands::list_jobs,
            crate::features::accounts::commands::accounts_list,
            crate::features::accounts::commands::account_setup_start,
            crate::features::accounts::commands::account_setup_cancel,
            crate::features::accounts::commands::account_setup_config,
            crate::features::accounts::commands::account_setup_retest,
            crate::features::accounts::commands::account_setup_verify,
            crate::features::accounts::commands::account_setup_trust_certificate,
            crate::features::accounts::commands::account_setup_finish,
            crate::features::accounts::oauth_commands::account_setup_oauth_provider,
            crate::features::accounts::oauth_commands::account_setup_oauth_start,
            crate::features::accounts::oauth_commands::account_setup_oauth_cancel,
            crate::features::accounts::oauth_commands::account_reauth,
            crate::features::accounts::oauth_commands::account_check_login,
            crate::features::accounts::oauth_commands::accounts_needing_auth,
            crate::features::accounts::settings_commands::account_details,
            crate::features::accounts::settings_commands::account_update_server,
            crate::features::accounts::settings_commands::account_update_identity,
            crate::features::accounts::settings_commands::account_setting_set,
            crate::features::accounts::settings_commands::identity_setting_set,
            crate::features::accounts::settings_commands::account_set_password,
            crate::features::accounts::settings_commands::account_remove,
            crate::features::accounts::settings_commands::account_rename,
        ])
        .events(collect_events![crate::events::CoreEventPayload]);
    with_options(with_view_contract(builder))
}

/// How the bindings are generated.
fn with_options(builder: Builder<tauri::Wry>) -> Builder<tauri::Wry> {
    builder
        .error_handling(ErrorHandlingMode::Result)
        // One TypeScript type per Rust type. Phase mode splits every type with
        // an `Option` field into `_Serialize` and `_Deserialize` shapes; none of
        // our types use directional serde attributes, so the split adds nothing.
        .disable_serde_phases()
        // Byte counts and row IDs stay far below 2^53, so a JS number holds them exactly.
        .dangerously_cast_bigints_to_number()
}

/// The view contract (3.1.4). The mailbox commands use these types; they
/// stay listed so the demo fixtures keep their names if a command changes.
fn with_view_contract(builder: Builder<tauri::Wry>) -> Builder<tauri::Wry> {
    builder
        .typ::<mrv_types::ViewSpec>()
        .typ::<mrv_types::ViewOptions>()
        .typ::<mrv_types::ViewHandle>()
        .typ::<mrv_types::ViewWindow>()
        .typ::<mrv_types::FolderNode>()
}

/// `apps/desktop/src/shared/core-client/bindings.ts`, generated, never edited by hand.
pub fn bindings_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/shared/core-client/bindings.ts")
}

/// Writes the TypeScript bindings.
///
/// # Errors
///
/// If the bindings can't be generated or written.
pub fn export_bindings() -> Result<(), Box<dyn std::error::Error>> {
    let header = "// Generated by `just bindings` from src-tauri. Do not edit.\n";
    builder().export(Typescript::default().header(header), bindings_path())?;
    Ok(())
}
