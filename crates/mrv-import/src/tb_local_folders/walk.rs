use std::io;
use std::path::{Path, PathBuf};

use mrv_types::FolderFlags;

use super::default_folders::default_folder;
use super::ignore::should_ignore_file;
use crate::ImportError;
use crate::listing::files_sorted;

/// One mbox folder found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFolder {
    /// The mbox file.
    pub path: PathBuf,
    /// The folder name, with Thunderbird's `%XX` file name escapes decoded.
    pub name: String,
    /// Index of the parent in the returned list; parents come first.
    pub parent: Option<usize>,
    pub flags: FolderFlags,
    /// Sidebar position for the default folders, `None` for the rest.
    pub sort_order: Option<i64>,
}

// ANCHOR: walk_local_folders
/// Every folder under a Local Folders directory, depth first. As in
/// Thunderbird's `nsMsgBrkMBoxStore::DiscoverChildFolders`, each file is an
/// mbox folder and its subfolders live in `<name>.sbd/`. Only top-level
/// folders can be default folders, as in Thunderbird.
///
/// # Errors
///
/// [`ImportError::Io`] if a directory can't be listed.
pub fn walk_local_folders(root: &Path) -> Result<Vec<ImportFolder>, ImportError> {
    let mut folders = Vec::new();
    visit(root, None, &mut folders)?;
    Ok(folders)
}
// ANCHOR_END: walk_local_folders

fn visit(dir: &Path, parent: Option<usize>, out: &mut Vec<ImportFolder>) -> io::Result<()> {
    for path in files_sorted(dir, |name| !should_ignore_file(name))? {
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let name = decode_file_name(&file_name);
        let special = if parent.is_none() {
            default_folder(&name)
        } else {
            None
        };
        out.push(ImportFolder {
            flags: FolderFlags::MAIL | special.map_or(FolderFlags::empty(), |(flags, _)| flags),
            sort_order: special.map(|(_, position)| position),
            path: path.clone(),
            name,
            parent,
        });
        let children = dir.join(format!("{file_name}.sbd"));
        if children.is_dir() {
            visit(&children, Some(out.len() - 1), out)?;
        }
    }
    Ok(())
}

/// Undoes Thunderbird's file name escaping (`NS_MsgHashIfNecessary` writes
/// characters a file system can't hold as `%XX`). Bad escapes stay as they are.
fn decode_file_name(name: &str) -> String {
    let bytes = name.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| hex_byte(bytes.get(i + 1..i + 3)))
            .flatten();
        match escaped {
            Some(byte) => (out.push(byte), i += 3),
            None => (out.push(bytes[i]), i += 1),
        };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Two hex digits as a byte.
fn hex_byte(pair: Option<&[u8]>) -> Option<u8> {
    let pair = pair.filter(|p| p.iter().all(u8::is_ascii_hexdigit))?;
    u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
