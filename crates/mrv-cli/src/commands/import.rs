use std::path::PathBuf;

use clap::ValueEnum;
use indicatif::{ProgressBar, ProgressStyle};
use mrv_core::{Core, CoreConfig};
use mrv_import::{ImportProgress, ImportReport, ImportSource, ProgressSink, import};
use mrv_types::CancelToken;

/// What kind of mailbox `mrv import` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    /// One mbox file
    Mbox,
    /// An .eml file, or a folder of them
    Eml,
    /// A maildir folder (with cur/ and new/)
    Maildir,
    /// Thunderbird's Local Folders, or another mbox-per-folder profile directory
    TbLocal,
}

impl Kind {
    fn source(self, path: PathBuf) -> ImportSource {
        match self {
            Kind::Mbox => ImportSource::Mbox(path),
            Kind::Eml => ImportSource::Eml(path),
            Kind::Maildir => ImportSource::Maildir(path),
            Kind::TbLocal => ImportSource::TbLocalFolders(path),
        }
    }
}

// ANCHOR: import_command
/// `mrv import <path> --kind …`: imports into Local Folders with a progress
/// bar on stderr and a one-line summary on stdout. Ctrl+C stops after the
/// current batch; what was committed stays.
pub async fn run(config: CoreConfig, path: PathBuf, kind: Kind) -> anyhow::Result<()> {
    let core = Core::open(config)?;
    let cancel = CancelToken::new();
    let on_ctrl_c = cancel.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            on_ctrl_c.cancel();
        }
    });
    let bar = Bar::new();
    let result = import(core.mailbox(), &kind.source(path), &bar, &cancel).await;
    bar.0.finish_and_clear();
    let report = result?;
    println!("{}", summary(&report));
    core.shutdown()?;
    Ok(())
}
// ANCHOR_END: import_command

/// `imported 1000, skipped 0`, plus the folder count and any cancellation.
fn summary(report: &ImportReport) -> String {
    let folders = if report.folders == 1 {
        "folder"
    } else {
        "folders"
    };
    let mut text = format!(
        "imported {}, skipped {} ({} {folders})",
        report.imported, report.skipped, report.folders
    );
    if report.cancelled {
        text.push_str(", stopped early");
    }
    text
}

/// A byte-based progress bar. indicatif hides it when stderr isn't a terminal.
struct Bar(ProgressBar);

impl Bar {
    fn new() -> Self {
        let style = ProgressStyle::with_template("{bar:40} {bytes}/{total_bytes} · {msg} · {eta}")
            .unwrap_or_else(|_| ProgressStyle::default_bar());
        Self(ProgressBar::new(0).with_style(style))
    }
}

impl ProgressSink for Bar {
    fn progress(&self, progress: ImportProgress) {
        self.0.set_length(progress.bytes_total);
        self.0.set_position(progress.bytes_done);
        self.0
            .set_message(format!("{} messages", progress.messages));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_read_naturally() {
        let one = ImportReport {
            imported: 1000,
            skipped: 0,
            folders: 1,
            cancelled: false,
        };
        assert_eq!(summary(&one), "imported 1000, skipped 0 (1 folder)");
        let stopped = ImportReport {
            imported: 2,
            skipped: 3,
            folders: 4,
            cancelled: true,
        };
        assert_eq!(
            summary(&stopped),
            "imported 2, skipped 3 (4 folders), stopped early"
        );
    }
}
