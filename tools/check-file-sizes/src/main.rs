//! `check-file-sizes`: fails when a source file is over its line limit.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod count;
mod limits;
mod walk;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;

/// Folders the rules apply to.
const MEASURED_DIRS: [&str; 2] = ["apps", "crates"];

#[derive(Parser)]
#[command(about = "Fail when a source file is longer than the rules allow")]
struct Args {
    /// Repo root to check
    #[arg(long, default_value = ".")]
    root: PathBuf,

    /// Generated files to skip, one per line
    #[arg(long, default_value = "tools/check-file-sizes/allowlist.txt")]
    allowlist: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match oversized_files(&args.root, &args.allowlist) {
        Ok(offenders) if offenders.is_empty() => ExitCode::SUCCESS,
        Ok(offenders) => {
            for line in &offenders {
                eprintln!("{line}");
            }
            eprintln!(
                "{} file(s) over the limit (01-rules-for-agents §4)",
                offenders.len()
            );
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("check-file-sizes: {error}");
            ExitCode::FAILURE
        }
    }
}

/// One line per file over its limit: `path: lines > limit`.
fn oversized_files(root: &Path, allowlist: &Path) -> std::io::Result<Vec<String>> {
    let allow = walk::read_allowlist(&root.join(allowlist))?;
    let mut offenders = Vec::new();
    for path in walk::source_files(root, &MEASURED_DIRS, &allow)? {
        let text = std::fs::read_to_string(root.join(&path))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let Some(lang) = count::Lang::from_file_name(name) else {
            continue;
        };
        let (lines, limit) = (
            count::count_code_lines(&text, lang),
            limits::limit_for(&path),
        );
        if lines > limit {
            offenders.push(format!("{}: {lines} lines > {limit}", path.display()));
        }
    }
    Ok(offenders)
}
