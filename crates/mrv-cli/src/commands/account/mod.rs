mod discover;
mod set_password;

use clap::{Subcommand, ValueEnum};
use mrv_core::CoreConfig;
use mrv_types::ServerRole;

/// `mrv account …`
#[derive(Subcommand)]
pub enum AccountCommand {
    /// Save a server's password in the system keychain (read without echo, or
    /// one line from piped input)
    SetPassword {
        /// The account's ID
        id: i64,
        /// Which of the account's servers the password is for
        #[arg(long, value_enum)]
        role: Role,
    },
    /// Look up an address's server settings: its provider's autoconfig file,
    /// Thunderbird's ISPDB, then its MX host's provider
    Discover {
        /// The email address
        email: String,
        /// Print the config as JSON (`null` when nothing is found)
        #[arg(long)]
        json: bool,
        /// Ask this ISPDB instead of Thunderbird's; `{{domain}}` is replaced
        /// by the domain, or the domain is appended
        #[arg(long)]
        ispdb_url: Option<String>,
    },
}

/// `--role`: the incoming (IMAP) or outgoing (SMTP) server.
#[derive(Clone, Copy, ValueEnum)]
pub enum Role {
    Incoming,
    Outgoing,
}

impl From<Role> for ServerRole {
    fn from(role: Role) -> Self {
        match role {
            Role::Incoming => Self::Incoming,
            Role::Outgoing => Self::Outgoing,
        }
    }
}

pub async fn run(config: CoreConfig, command: AccountCommand) -> anyhow::Result<()> {
    match command {
        AccountCommand::SetPassword { id, role } => {
            set_password::run(config, id, role.into()).await
        }
        AccountCommand::Discover {
            email,
            json,
            ispdb_url,
        } => discover::run(email, json, ispdb_url).await,
    }
}
