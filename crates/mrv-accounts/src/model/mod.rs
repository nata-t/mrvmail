mod account_config;
mod placeholders;
mod server_config;

pub use account_config::{AccountConfig, IdentityDraft};
pub(crate) use placeholders::contains_placeholder;
pub use placeholders::{PlaceholderValues, replace_placeholders};
pub use server_config::{ConfigSource, ServerConfig};
