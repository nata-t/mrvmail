use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// Build output and dependencies, never our code.
const SKIP_DIRS: [&str; 5] = ["target", "node_modules", "dist", "gen", ".git"];

/// Every measured source file under `dirs` (relative to `root`), except the
/// allowlisted ones. Paths come back relative to `root`, sorted.
///
/// # Errors
///
/// If a folder can't be read.
pub fn source_files(
    root: &Path,
    dirs: &[&str],
    allow: &HashSet<PathBuf>,
) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for dir in dirs {
        collect(root, &root.join(dir), &mut found)?;
    }
    found.retain(|path| !allow.contains(path));
    found.sort();
    Ok(found)
}

fn collect(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if !SKIP_DIRS.contains(&name) {
                collect(root, &path, found)?;
            }
        } else if crate::count::Lang::from_file_name(name).is_some() {
            found.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
        }
    }
    Ok(())
}

/// Reads `allowlist.txt`: one repo-relative path per line, `#` starts a comment.
///
/// # Errors
///
/// If the file can't be read.
pub fn read_allowlist(path: &Path) -> io::Result<HashSet<PathBuf>> {
    let text = std::fs::read_to_string(path)?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(PathBuf::from)
        .collect())
}
