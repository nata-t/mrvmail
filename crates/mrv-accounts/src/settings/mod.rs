//! Typed account and identity settings, and the app-scope `autoconfig.*`
//! options, over the `settings` table.

mod autoconfig_keys;
mod identity_keys;
mod keys;
mod values;

pub use autoconfig_keys::{
    GUESS_SSL_ONLY, GUESS_TIMEOUT_S, ISPDB_URL, SEND_EMAIL_ADDRESS, USE_ISPDB, setup_options,
};
pub use identity_keys::IdentitySettingKey;
pub use keys::{AccountSettingKey, DELETE_MODELS, ValueKind};
pub use values::{AccountSettings, DeleteModel, IdentitySettings};
