//! `mrv-bench report`: every budget the benches measured, against its limit.

mod results;
mod table;

pub use results::{
    Row, imap_sync_result_path, imap_sync_run, import_result_path, import_run,
    new_mail_latency_result_path, rows, workspace_root,
};
pub use table::markdown;

use std::fs;

use anyhow::Context;
use serde::Serialize;

use crate::machine::{Machine, describe};

#[derive(Serialize)]
struct Results<'a> {
    date: String,
    commit: String,
    corpus_messages: Option<u32>,
    machine: &'a Machine,
    rows: &'a [Row],
}

fn commit() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map_or_else(|| "unknown".into(), |sha| sha.trim().to_owned())
}

// ANCHOR: write_report
/// Writes `bench/results/<date>-<sha>.json` and `.md`, and returns the table.
///
/// # Errors
///
/// If nothing was measured yet, or the files can't be written.
pub fn write_report() -> anyhow::Result<String> {
    let rows = rows();
    anyhow::ensure!(!rows.is_empty(), "no results yet; run `just bench`");
    let machine = describe();
    let corpus = import_run().map(|run| run.messages);
    let date = jiff::ZonedDateTime::now().strftime("%Y-%m-%d").to_string();
    let commit = commit();
    let dir = workspace_root().join("bench/results");
    fs::create_dir_all(&dir).context("can't create bench/results")?;
    let name = format!("{date}-{commit}");
    let results = Results {
        date,
        commit,
        corpus_messages: corpus,
        machine: &machine,
        rows: &rows,
    };
    fs::write(
        dir.join(format!("{name}.json")),
        serde_json::to_vec_pretty(&results)?,
    )?;
    let table = markdown(&rows, &machine, corpus);
    fs::write(dir.join(format!("{name}.md")), &table)?;
    Ok(table)
}
// ANCHOR_END: write_report
