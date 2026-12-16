use std::path::Path;
use std::time::Instant;

use anyhow::Context;
use mrv_import::{ImportSource, NoProgress, import};
use mrv_types::CancelToken;
use serde::{Deserialize, Serialize};

use crate::open_core;

/// One timed import of a whole corpus (B7).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ImportRun {
    /// A corpus is at most 500,000 messages, so `u32` converts to `f64` exactly.
    pub messages: u32,
    pub seconds: f64,
}

impl ImportRun {
    #[must_use]
    pub fn per_second(&self) -> f64 {
        if self.seconds > 0.0 {
            f64::from(self.messages) / self.seconds
        } else {
            0.0
        }
    }

    /// Seconds 500,000 messages would take at this rate: B7's budget is 300.
    #[must_use]
    pub fn projected_500k(&self) -> f64 {
        let rate = self.per_second();
        if rate > 0.0 {
            500_000.0 / rate
        } else {
            f64::INFINITY
        }
    }
}

#[derive(Deserialize)]
struct Folder {
    file: String,
}

#[derive(Deserialize)]
struct Manifest {
    folders: Vec<Folder>,
}

// ANCHOR: timed_import
/// Imports every mbox a corpus's `corpus.json` lists into the core at `data`,
/// and times the whole run, from opening the core to the last commit.
///
/// # Errors
///
/// If the manifest can't be read or an import fails.
pub async fn timed_import(corpus: &Path, data: &Path) -> anyhow::Result<ImportRun> {
    let manifest: Manifest = serde_json::from_slice(
        &std::fs::read(corpus.join("corpus.json")).context("no corpus.json; generate a corpus")?,
    )?;
    let started = Instant::now();
    let core = open_core(data)?;
    let mut messages: u64 = 0;
    for folder in &manifest.folders {
        let source = ImportSource::Mbox(corpus.join(&folder.file));
        let report = import(core.mailbox(), &source, &NoProgress, &CancelToken::new()).await?;
        messages += report.imported + report.skipped;
    }
    core.shutdown()?;
    Ok(ImportRun {
        messages: u32::try_from(messages).unwrap_or(u32::MAX),
        seconds: started.elapsed().as_secs_f64(),
    })
}
// ANCHOR_END: timed_import
