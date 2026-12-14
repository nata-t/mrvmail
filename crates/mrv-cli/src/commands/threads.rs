use clap::Subcommand;
use mrv_core::{Core, CoreConfig};
use mrv_types::AccountId;

/// `mrv threads …`
#[derive(Debug, Subcommand)]
pub enum ThreadsCommand {
    /// Re-thread every message of an account with the current threading settings
    Rebuild {
        /// The account's ID (Local Folders is usually 1)
        #[arg(long)]
        account: i64,
    },
}

// ANCHOR: threads_rebuild
/// Runs a `threads` subcommand and prints one summary line.
pub async fn run(config: CoreConfig, command: ThreadsCommand) -> anyhow::Result<()> {
    let core = Core::open(config)?;
    match command {
        ThreadsCommand::Rebuild { account } => {
            let report = core.mailbox().rebuild_threads(AccountId(account)).await?;
            println!(
                "rebuilt {} threads from {} messages",
                report.threads, report.messages
            );
        }
    }
    core.shutdown()?;
    Ok(())
}
// ANCHOR_END: threads_rebuild
