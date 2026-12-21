use std::io::{BufRead, IsTerminal};

use anyhow::{Context, bail};
use mrv_accounts::{AccountService, Secret};
use mrv_core::{Core, CoreConfig};
use mrv_types::{AccountId, ServerRole};

/// `mrv account set-password <id> --role incoming|outgoing`.
pub async fn run(config: CoreConfig, account: i64, role: ServerRole) -> anyhow::Result<()> {
    let core = Core::open(config)?;
    let result = save(core.accounts(), AccountId(account), role, read_secret).await;
    core.shutdown()?;
    result?;
    println!(
        "saved the {} password for account {account}",
        role.as_db_str()
    );
    Ok(())
}

// ANCHOR: save_password
/// Finds the server first, so a wrong ID fails before anything is typed, then
/// reads the password and hands it to the keychain.
async fn save(
    accounts: &AccountService,
    account: AccountId,
    role: ServerRole,
    read: impl FnOnce() -> anyhow::Result<Secret>,
) -> anyhow::Result<()> {
    let server = accounts.server_id(account, role).await?;
    let secret = read()?;
    accounts.set_password(server, secret).await?;
    Ok(())
}
// ANCHOR_END: save_password

/// Prompts without echo on a terminal; otherwise reads one line from stdin.
fn read_secret() -> anyhow::Result<Secret> {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        let password =
            rpassword::prompt_password("Password: ").context("couldn't read the password")?;
        return checked(password);
    }
    read_line(stdin.lock())
}

fn read_line(mut input: impl BufRead) -> anyhow::Result<Secret> {
    let mut line = String::new();
    input
        .read_line(&mut line)
        .context("couldn't read the password")?;
    let password = line.strip_suffix('\n').unwrap_or(&line);
    checked(password.strip_suffix('\r').unwrap_or(password).to_owned())
}

fn checked(password: String) -> anyhow::Result<Secret> {
    if password.is_empty() {
        bail!("the password is empty");
    }
    Ok(Secret::new(password))
}

#[cfg(test)]
#[path = "set_password_tests.rs"]
mod tests;
