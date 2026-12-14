use std::fs;
use std::path::{Path, PathBuf};

use mrv_types::MessageFlags;

use super::info::flags_from_file_name;
use crate::ImportError;
use crate::listing::files_sorted;

/// One message from a maildir, with the flags from its file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaildirMessage {
    pub path: PathBuf,
    pub flags: MessageFlags,
    pub raw: Vec<u8>,
}

/// The message files of the maildir at `dir`: `cur/` then `new/`, each
/// sorted by name. `tmp/` holds deliveries in progress and is skipped, as
/// Thunderbird's maildir store does. Thunderbird only reads `cur/`; other
/// programs leave unseen mail in `new/`, so we read both.
///
/// # Errors
///
/// [`ImportError::Io`] if a folder can't be listed.
pub fn maildir_files(dir: &Path) -> Result<Vec<PathBuf>, ImportError> {
    let mut files = files_sorted(&dir.join("cur"), |_| true)?;
    files.extend(files_sorted(&dir.join("new"), |_| true)?);
    Ok(files)
}

/// Reads one message file.
///
/// # Errors
///
/// [`ImportError::Io`] if the file can't be read.
pub fn read_maildir_message(path: &Path) -> Result<MaildirMessage, ImportError> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok(MaildirMessage {
        flags: flags_from_file_name(&name),
        raw: fs::read(path)?,
        path: path.to_path_buf(),
    })
}
