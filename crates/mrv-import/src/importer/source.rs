use std::path::PathBuf;

/// What to import. Each kind becomes folders under Local Folders.
#[derive(Debug, Clone, PartialEq, Eq)]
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
