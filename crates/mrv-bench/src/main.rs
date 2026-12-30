//! `mrv-bench`: the timed import (B7), the folder refresh (Phase 8), the
//! message sync (B8, B9) and the report over every benchmark.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use mrv_bench::report::{
    imap_sync_result_path, import_result_path, new_mail_latency_result_path, write_report,
};
use mrv_bench::{
    LATENCY_BUDGET_MS, NOOP_RUNS, RefreshTiming, new_mail_latency, refresh_dovecot, refresh_fake,
    timed_dovecot_sync, timed_import,
};

#[derive(Parser)]
#[command(
    name = "mrv-bench",
    about = "Benchmarks for mrvmail's performance budgets"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Import a generated corpus into a fresh data folder and time it (B7)
    Import {
        /// The folder `mrv corpus generate` wrote
        #[arg(long)]
        corpus: PathBuf,
        /// The data folder to import into; it should be empty
        #[arg(long)]
        data: PathBuf,
    },
    /// Time a whole folder refresh on the fake server, or on the local
    /// Dovecot of `just integration-up` (seed it with `seed-bench-folders.sh`)
    FolderRefresh {
        /// Folders on the fake server besides INBOX (budget: 500 in under 1 s)
        #[arg(long, default_value_t = 500)]
        folders: usize,
        /// Use the local Dovecot instead (budget: 100 folders in under 500 ms)
        #[arg(long)]
        dovecot: bool,
    },
    /// Time the first header sync of alice's INBOX on the local Dovecot
    /// (B8; fill it with `tools/docker/load-corpus.sh --messages 50000`),
    /// then the unchanged QRESYNC syncs after it (B9)
    ImapSync,
    /// Time new mail from an APPEND on the local Dovecot to the rebuilt
    /// Inbox view, 20 times (B10: p95 within 3 s; `just dovecot-up` first)
    NewMailLatency,
    /// Write bench/results/<date>-<sha>.json and .md from the latest results
    Report,
}

fn print_refresh(server: &str, timing: RefreshTiming) {
    println!(
        "{server}: {} folders refreshed in {:.1} ms (again, unchanged: {:.1} ms)",
        timing.folders, timing.first_ms, timing.again_ms
    );
}

/// Leaves a timing where the report reads it, making the folder if needed.
fn write_result(path: &std::path::Path, value: &impl serde::Serialize) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(std::fs::write(path, serde_json::to_vec_pretty(value)?)?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Import { corpus, data } => {
            let run = timed_import(&corpus, &data).await?;
            println!(
                "imported {} messages in {:.1} s ({:.0} a second; 500k would take {:.0} s, budget 300)",
                run.messages,
                run.seconds,
                run.per_second(),
                run.projected_500k()
            );
            write_result(&import_result_path(), &run)?;
        }
        Command::FolderRefresh { folders, dovecot } => {
            if dovecot {
                print_refresh("dovecot", refresh_dovecot().await?);
            } else {
                print_refresh("fake server", refresh_fake(folders).await?);
            }
        }
        Command::ImapSync => {
            let timing = timed_dovecot_sync().await?;
            println!(
                "dovecot: {} headers synced in {:.1} s (budget 30); unchanged QRESYNC sync, median of {NOOP_RUNS}: {:.1} ms (budget 200)",
                timing.messages, timing.first_s, timing.noop_ms
            );
            write_result(&imap_sync_result_path(), &timing)?;
        }
        Command::NewMailLatency => {
            let timing = new_mail_latency().await?;
            println!(
                "dovecot: new mail in the open Inbox view after p50 {:.0} ms, p95 {:.0} ms, max {:.0} ms over {} runs (budget: p95 <= {LATENCY_BUDGET_MS:.0} ms)",
                timing.p50_ms, timing.p95_ms, timing.max_ms, timing.runs
            );
            write_result(&new_mail_latency_result_path(), &timing)?;
            anyhow::ensure!(timing.p95_ms <= LATENCY_BUDGET_MS, "B10 is over budget");
        }
        Command::Report => print!("{}", write_report()?),
    }
    Ok(())
}
