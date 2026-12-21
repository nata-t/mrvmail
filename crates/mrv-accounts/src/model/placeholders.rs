use super::{AccountConfig, ServerConfig};
use crate::AccountsError;

/// What the user typed on the email step.
#[derive(Debug, Clone)]
pub struct PlaceholderValues {
    pub real_name: String,
    pub email: String,
}

// ANCHOR: replace_placeholders
/// Fills `%EMAILADDRESS%`, `%EMAILLOCALPART%`, `%EMAILDOMAIN%` and `%REALNAME%`
/// into the usernames, hosts, identity and provider name of a config
/// (`AccountConfig.replaceVariables`). Every placeholder may appear in every
/// field. The domain is lowercased; the address keeps the user's case.
///
/// Unlike Thunderbird, outgoing alternatives are filled too: Thunderbird skips
/// them, and they would keep a literal `%EMAILADDRESS%` username.
///
/// # Errors
///
/// [`AccountsError::InvalidAddress`] unless the address has exactly one `@`
/// with text on both sides, and [`AccountsError::EmptyName`] for an empty name.
pub fn replace_placeholders(
    config: &mut AccountConfig,
    values: &PlaceholderValues,
) -> Result<(), AccountsError> {
    let pairs = placeholder_pairs(values)?;
    let servers = std::iter::once(&mut config.incoming)
        .chain(config.incoming_alternatives.iter_mut())
        .chain(std::iter::once(&mut config.outgoing))
        .chain(config.outgoing_alternatives.iter_mut());
    for server in servers {
        replace_in_server(server, &pairs);
    }
    for field in [
        &mut config.identity.real_name,
        &mut config.identity.email,
        &mut config.display_name,
    ] {
        *field = replace_all(field, &pairs);
    }
    Ok(())
}
// ANCHOR_END: replace_placeholders

fn placeholder_pairs(
    values: &PlaceholderValues,
) -> Result<[(&'static str, String); 4], AccountsError> {
    let invalid = || AccountsError::InvalidAddress(values.email.clone());
    let mut parts = values.email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid());
    };
    let domain = domain.trim();
    if local.is_empty() || domain.is_empty() {
        return Err(invalid());
    }
    if values.real_name.is_empty() {
        return Err(AccountsError::EmptyName);
    }
    let [address, local_part, domain_name, real_name] = PLACEHOLDERS;
    Ok([
        (address, values.email.clone()),
        (local_part, local.to_owned()),
        (domain_name, domain.to_lowercase()),
        (real_name, values.real_name.clone()),
    ])
}

/// The placeholders an autoconfig file may use (`AccountConfig.replaceVariables`).
const PLACEHOLDERS: [&str; 4] = [
    "%EMAILADDRESS%",
    "%EMAILLOCALPART%",
    "%EMAILDOMAIN%",
    "%REALNAME%",
];

/// Whether `text` still holds a placeholder that was never filled in.
pub(crate) fn contains_placeholder(text: &str) -> bool {
    PLACEHOLDERS.iter().any(|name| text.contains(name))
}

fn replace_in_server(server: &mut ServerConfig, pairs: &[(&str, String)]) {
    server.username = replace_all(&server.username, pairs);
    server.host = replace_all(&server.host, pairs);
}

fn replace_all(text: &str, pairs: &[(&str, String)]) -> String {
    pairs.iter().fold(text.to_owned(), |acc, (name, value)| {
        acc.replace(name, value)
    })
}

#[cfg(test)]
#[path = "placeholders_tests.rs"]
mod tests;
