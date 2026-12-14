use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What to import. Each kind becomes folders under Local Folders. It is also
/// an import job's payload, stored as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "path")]
pub enum ImportSource {
    /// One mbox file; it becomes one folder named after the file.
    Mbox(PathBuf),
    /// One `.eml` file, or a folder of them; it becomes one folder.
    Eml(PathBuf),
    /// One maildir (with `cur/` and `new/`); it becomes one folder.
    Maildir(PathBuf),
    /// A Thunderbird Local Folders directory (or an IMAP offline store); its
    /// folder tree is copied as it is.
    TbLocalFolders(PathBuf),
}

impl ImportSource {
    /// The file or directory the source reads.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::Mbox(path)
            | Self::Eml(path)
            | Self::Maildir(path)
            | Self::TbLocalFolders(path) => path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_serialize_as_kind_and_path() {
        let source = ImportSource::TbLocalFolders("/home/me/Local Folders".into());
        let json = serde_json::to_value(&source).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "TbLocalFolders", "path": "/home/me/Local Folders" })
        );
        assert_eq!(
            serde_json::from_value::<ImportSource>(json).unwrap(),
            source
        );
    }
}
