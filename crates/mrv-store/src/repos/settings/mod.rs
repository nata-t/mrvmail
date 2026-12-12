mod scope;
mod settings_repo;

pub use scope::SettingScope;
pub use settings_repo::{delete_setting, get_setting, set_setting};
