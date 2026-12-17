use serde::Serialize;

/// What asking to open an attachment did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OpenAttachmentOutcome {
    /// Handed to the system app.
    Opened,
    /// A file that could run as a program (`.desktop`, `.sh`, …): the user
    /// must confirm, then the UI asks again with `confirmed`.
    NeedsConfirmation { file_name: String },
}

/// Where Save all wrote the attachments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct SavedAttachments {
    pub dir: String,
    /// The file names written, renumbered where a file already existed.
    pub files: Vec<String>,
}
