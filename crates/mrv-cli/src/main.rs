//! `mrv`: mrv-core from the terminal, with no window.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod commands;

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use mrv_core::CoreConfig;

/// The same folder Tauri's `app_data_dir` resolves to for the desktop app.
const APP_ID: &str = "app.mrvmail.desktop";

#[derive(Parser)]
#[command(name = "mrv", version, about = "mrvmail from the terminal")]
struct Cli {
    /// Data folder [default: $MRV_DATA_DIR, else ~/.local/share/app.mrvmail.desktop]
    #[allow(clippy::doc_markdown)] // clap prints this as --help text, so no backticks
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the core version, data folder, schema version and database size
    Info {
        /// Print JSON instead of aligned text
        #[arg(long)]
        json: bool,
    },
    /// Import a mailbox into Local Folders
    Import {
        /// The mbox file, .eml file or folder, maildir, or Local Folders directory
        path: PathBuf,
        /// What kind of mailbox the path is
        #[arg(long, value_enum)]
        kind: commands::import::Kind,
    },
    /// Show one message: header fields, body choice and attachments
    Show {
        /// The message's ID
        id: i64,
        /// Also print its numbered MIME parts
        #[arg(long)]
        tree: bool,
    },
    /// Work with conversation threads
    Threads {
        #[command(subcommand)]
        command: commands::threads::ThreadsCommand,
    },
    /// Work with accounts
    Account {
        #[command(subcommand)]
        command: commands::account::AccountCommand,
    },
    /// Generate the benchmark corpus
    Corpus {
        #[command(subcommand)]
        command: commands::corpus::CorpusCommand,
    },
    /// Talk to an account's server
    Sync {
        #[command(subcommand)]
        command: commands::sync::SyncCommand,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // The corpus is plain files: only the other commands open a data folder.
    let config = || resolve_config(cli.data_dir.clone());
    match cli.command {
        Command::Info { json } => commands::info::run(config()?, json).await,
        Command::Import { path, kind } => commands::import::run(config()?, path, kind).await,
        Command::Show { id, tree } => commands::show::run(config()?, id, tree).await,
        Command::Threads { command } => commands::threads::run(config()?, command).await,
        Command::Account { command } => commands::account::run(config()?, command).await,
        Command::Corpus { command } => commands::corpus::run(command),
        Command::Sync { command } => commands::sync::run(config()?, command).await,
    }
}

/// `--data-dir` wins, then `MRV_DATA_DIR`, then the desktop app's folder.
fn resolve_config(flag: Option<PathBuf>) -> anyhow::Result<CoreConfig> {
    if let Some(data_dir) = flag {
        return Ok(CoreConfig::new(data_dir));
    }
    let default = dirs::data_dir()
        .ok_or_else(|| anyhow::anyhow!("no home folder; pass --data-dir"))?
        .join(APP_ID);
    Ok(CoreConfig::from_env_or(default))
}
