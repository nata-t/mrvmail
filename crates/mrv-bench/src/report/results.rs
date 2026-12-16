use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::ImportRun;

/// The workspace root, where `target/` and `bench/` live.
#[must_use]
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where `mrv-bench import` leaves its timing for the report.
#[must_use]
pub fn import_result_path() -> PathBuf {
    workspace_root().join("target/mrv-bench/import.json")
}

/// The timed import's result, if `mrv-bench import` has run.
#[must_use]
pub fn import_run() -> Option<ImportRun> {
    let bytes = fs::read(import_result_path()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// One budget's measured value against its limit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub budget: &'static str,
    pub measure: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub limit: f64,
    pub met: bool,
}

impl Row {
    #[must_use]
    pub fn new(budget: &'static str, measure: &'static str, value: f64, limit: f64) -> Self {
        let unit = if budget == "B7" { "s" } else { "ms" };
        Self {
            budget,
            measure,
            value,
            unit,
            limit,
            met: value <= limit,
        }
    }
}

/// Criterion's mean for `group/function`, in milliseconds.
fn criterion_mean_ms(group: &str, function: &str) -> Option<f64> {
    let path = workspace_root()
        .join("target/criterion")
        .join(group)
        .join(function)
        .join("new/estimates.json");
    let json: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    Some(json["mean"]["point_estimate"].as_f64()? / 1_000_000.0)
}

// ANCHOR: rows
/// Every budget the benches measured, read from Criterion's results and the
/// timed import.
#[must_use]
pub fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(ms) = criterion_mean_ms("B3", "open_first_window") {
        rows.push(Row::new(
            "B3",
            "Open the Inbox (first window of rows)",
            ms,
            100.0,
        ));
    }
    if let Some(ms) = criterion_mean_ms("B5", "switch_sort_or_threading") {
        rows.push(Row::new("B5", "Change the sort or threading", ms, 300.0));
    }
    if let Some(run) = import_run() {
        let measure = "Import 500k messages (projected from the timed run)";
        rows.push(Row::new("B7", measure, run.projected_500k(), 300.0));
    }
    rows
}
// ANCHOR_END: rows
