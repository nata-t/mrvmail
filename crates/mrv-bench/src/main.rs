//! `mrv-bench`: the timed import (B7) and the report over every benchmark.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use mrv_bench::report::{import_result_path, write_report};
use mrv_bench::timed_import;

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
    /// Write bench/results/<date>-<sha>.json and .md from the latest results
    Report,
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
            let path = import_result_path();
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(path, serde_json::to_vec_pretty(&run)?)?;
        }
        Command::Report => print!("{}", write_report()?),
    }
    Ok(())
}
