//! `mrv sync folders <account-id>`: refresh an account's folders from its
//! server and print the tree.
use std::fmt::Write;

use clap::Subcommand;
use mrv_core::{Core, CoreConfig};
use mrv_types::{AccountId, FolderNode};

#[derive(Subcommand)]
pub enum SyncCommand {
    /// List the server's folders, reconcile the local tree and print it
    Folders {
        /// The account's ID
        id: i64,
    },
}

pub async fn run(config: CoreConfig, command: SyncCommand) -> anyhow::Result<()> {
    let SyncCommand::Folders { id } = command;
    let account = AccountId(id);
    let core = Core::open(config)?;
    let result = refresh(&core, account).await;
    core.shutdown()?;
    print!("{}", result?);
    Ok(())
}

async fn refresh(core: &Core, account: AccountId) -> anyhow::Result<String> {
    let report = core.sync().refresh_folders(account).await?;
    let roots = core.mailbox().list_folders().await?;
    let mut text = format!(
        "{} folders listed; {} added, {} changed, {} removed\n",
        report.listed,
        report.applied.inserted.len(),
        report.applied.updated.len(),
        report.applied.deleted.len()
    );
    for root in roots.iter().filter(|r| r.account_id == account) {
        write_tree(&mut text, &root.children, 0);
    }
    Ok(text)
}

/// One line per folder, indented two spaces a level, counts after the name.
fn write_tree(text: &mut String, nodes: &[FolderNode], depth: usize) {
    for node in nodes {
        // Writing to a String can't fail.
        let _ = writeln!(
            text,
            "{:indent$}{} ({} unread of {})",
            "",
            node.name,
            node.unread_count,
            node.total_count,
            indent = depth * 2
        );
        write_tree(text, &node.children, depth + 1);
    }
}

#[cfg(test)]
mod tests {
    use mrv_types::{AccountId, FolderId};

    use super::*;

    #[test]
    fn the_tree_is_indented_with_counts() {
        let leaf = |id, name: &str| FolderNode {
            id: FolderId(id),
            account_id: AccountId(1),
            parent_id: None,
            name: name.into(),
            flags: 0,
            total_count: 4,
            unread_count: 1,
            children: vec![],
        };
        let inbox = FolderNode {
            children: vec![leaf(2, "Receipts")],
            ..leaf(1, "INBOX")
        };
        let mut text = String::new();
        write_tree(&mut text, &[inbox], 0);
        assert_eq!(text, "INBOX (1 unread of 4)\n  Receipts (1 unread of 4)\n");
    }
}
