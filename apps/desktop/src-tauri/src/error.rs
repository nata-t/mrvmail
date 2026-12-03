use serde::Serialize;

/// What a failed command returns to the UI. The core-client exposes it as the
/// `CoreError` union.
#[derive(Debug, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum CommandError {
    Core { message: String },
}

impl From<mrv_core::CoreError> for CommandError {
    fn from(error: mrv_core::CoreError) -> Self {
        tracing::warn!(%error, "command failed");
        Self::Core {
            message: error.to_string(),
        }
    }
}
