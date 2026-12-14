use std::fs;
use std::path::{Path, PathBuf};

use crate::ImportError;
use crate::listing::files_sorted;

/// One message read from an `.eml` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmlMessage {
    pub path: PathBuf,
    pub raw: Vec<u8>,
}

/// The files to import from `path`: the file itself, or every `.eml` file in
/// the directory (any case), sorted by name.
///
/// # Errors
///
/// [`ImportError::Io`] if `path` can't be read.
pub fn eml_files(path: &Path) -> Result<Vec<PathBuf>, ImportError> {
    if fs::metadata(path)?.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    let is_eml = |name: &str| {
        Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("eml"))
    };
    Ok(files_sorted(path, is_eml)?)
}

/// Reads one `.eml` file.
///
/// # Errors
///
/// [`ImportError::Io`] if the file can't be read.
pub fn read_eml(path: &Path) -> Result<EmlMessage, ImportError> {
    Ok(EmlMessage {
        path: path.to_path_buf(),
        raw: fs::read(path)?,
    })
}
