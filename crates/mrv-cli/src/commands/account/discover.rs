use std::fmt::Write as _;

use mrv_accounts::{
    AccountConfig, Autoconfig, AutoconfigOptions, ConfigSource, DEFAULT_ISPDB_URL, ServerConfig,
    discover,
};
use mrv_net::{HickoryMxResolver, HttpClient, MxResolver};
use mrv_types::CancelToken;

/// `mrv account discover <email> [--json] [--ispdb-url <url>]`: asks the
/// provider, the ISPDB and the MX host's provider, as the Add Account screen
/// does, and prints what it finds. Ctrl-C stops the search.
pub async fn run(email: String, json: bool, ispdb_url: Option<String>) -> anyhow::Result<()> {
    let cx = Autoconfig::new(
        HttpClient::new()?,
        HickoryMxResolver::from_system()?,
        options(ispdb_url),
    );
    let cancel = CancelToken::new();
    let on_ctrl_c = cancel.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            on_ctrl_c.cancel();
        }
    });
    print!("{}", report(&cx, &email, json, &cancel).await?);
    Ok(())
}

/// The default options, with `--ispdb-url` replacing the ISPDB.
fn options(ispdb_url: Option<String>) -> AutoconfigOptions {
    AutoconfigOptions {
        ispdb_url: ispdb_url.unwrap_or_else(|| DEFAULT_ISPDB_URL.to_owned()),
        ..AutoconfigOptions::default()
    }
}

// ANCHOR: report
/// Runs discovery and renders the result: the config as JSON (`null` when
/// nothing was found), or a few aligned lines.
async fn report<R: MxResolver>(
    cx: &Autoconfig<R>,
    email: &str,
    json: bool,
    cancel: &CancelToken,
) -> anyhow::Result<String> {
    let found = discover(cx, email, cancel).await?;
    if json {
        return Ok(serde_json::to_string_pretty(&found)? + "\n");
    }
    Ok(match found {
        Some(config) => describe(&config),
        None => format!("no settings found for {email}\n"),
    })
}
// ANCHOR_END: report

fn describe(config: &AccountConfig) -> String {
    let mut text = format!("{} (from {})\n", config.display_name, source(config.source));
    let rows = [
        ("incoming", &config.incoming, &config.incoming_alternatives),
        ("outgoing", &config.outgoing, &config.outgoing_alternatives),
    ];
    for (role, first, others) in rows {
        let _ = writeln!(text, "{role:<9} {}", server(first));
        for other in others {
            let _ = writeln!(text, "{:<9} {}", "  or", server(other));
        }
    }
    text
}

fn server(server: &ServerConfig) -> String {
    format!(
        "{} {}:{}  {}  {}  user {}",
        server.protocol.as_db_str(),
        server.host,
        server.port,
        server.security.as_db_str(),
        server.auth.as_db_str(),
        server.username,
    )
}

fn source(source: ConfigSource) -> &'static str {
    match source {
        ConfigSource::Isp { https: true } => "the provider, over https",
        ConfigSource::Isp { https: false } => "the provider, over http",
        ConfigSource::Ispdb => "Thunderbird's ISPDB",
        ConfigSource::Mx => "the MX host's provider",
        ConfigSource::Guess => "guessing",
        ConfigSource::User => "the user",
    }
}

#[cfg(test)]
#[path = "discover_tests.rs"]
mod tests;
