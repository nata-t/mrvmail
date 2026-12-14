use std::fs;
use std::path::{Path, PathBuf};

use mrv_types::FolderFlags;

use super::ImportSource;
use crate::{ImportError, default_folder, eml_files, maildir_files, walk_local_folders};

/// Where one folder's messages come from.
#[derive(Debug, Clone)]
pub enum Content {
    Mbox(PathBuf),
    Eml(Vec<PathBuf>),
    Maildir(Vec<PathBuf>),
}

/// One folder to create and fill. `parent` indexes the plan; parents come first.
#[derive(Debug, Clone)]
pub struct PlannedFolder {
    pub name: String,
    pub parent: Option<usize>,
    pub flags: FolderFlags,
    pub sort_order: Option<i64>,
    pub content: Content,
}

/// The folders a source turns into, and their total size in bytes.
///
/// # Errors
///
/// [`ImportError::Io`] if the source path doesn't exist or can't be listed.
/// A missing maildir would otherwise look like an empty one.
pub fn plan(source: &ImportSource) -> Result<(Vec<PlannedFolder>, u64), ImportError> {
    fs::metadata(source.path())?;
    let folders = match source {
        ImportSource::Mbox(path) => vec![top_level(path, Content::Mbox(path.clone()))],
        ImportSource::Eml(path) => vec![top_level(path, Content::Eml(eml_files(path)?))],
        ImportSource::Maildir(path) => {
            vec![top_level(path, Content::Maildir(maildir_files(path)?))]
        }
        ImportSource::TbLocalFolders(root) => walk_local_folders(root)?
            .into_iter()
            .map(|f| PlannedFolder {
                name: f.name,
                parent: f.parent,
                flags: f.flags,
                sort_order: f.sort_order,
                content: Content::Mbox(f.path),
            })
            .collect(),
    };
    let bytes = folders.iter().map(|f| content_bytes(&f.content)).sum();
    Ok((folders, bytes))
}

/// A single-folder source, named after its file or directory. A name like
/// "Inbox" gets that default folder's flags.
fn top_level(path: &Path, content: Content) -> PlannedFolder {
    let name = path.file_stem().map_or_else(
        || "Imported".to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let special = default_folder(&name);
    PlannedFolder {
        flags: FolderFlags::MAIL | special.map_or(FolderFlags::empty(), |(flags, _)| flags),
        sort_order: special.map(|(_, position)| position),
        name,
        parent: None,
        content,
    }
}

fn content_bytes(content: &Content) -> u64 {
    let size = |path: &PathBuf| fs::metadata(path).map_or(0, |m| m.len());
    match content {
        Content::Mbox(path) => size(path),
        Content::Eml(files) | Content::Maildir(files) => files.iter().map(size).sum(),
    }
}
