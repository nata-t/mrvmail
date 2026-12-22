mod scope;
mod settings_repo;

pub use scope::SettingScope;
pub use settings_repo::{delete_scope, delete_setting, get_setting, list_settings, set_setting};
