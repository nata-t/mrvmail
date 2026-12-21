use super::xml_servers::{read_incoming, read_outgoing};
use super::xml_tree::{Element, parse_tree};
use super::{AutoconfigError, sanitize};
use crate::model::{AccountConfig, ConfigSource, IdentityDraft, ServerConfig};

// ANCHOR: parse_client_config
/// Reads an autoconfig file (`config-v1.1.xml`) into a config
/// (`readFromXML`). The first usable `<incomingServer>` (IMAP for now) and
/// `<outgoingServer>` win; the other usable ones become alternatives, and
/// unusable ones are skipped. Placeholders such as `%EMAILLOCALPART%` stay in
/// place until `replace_placeholders`.
///
/// # Errors
///
/// [`AutoconfigError`] when the XML is malformed, has no provider or domain,
/// or has no usable incoming or outgoing server; for a missing server, the
/// error of the last one tried.
pub fn parse_client_config(
    xml: &str,
    source: ConfigSource,
) -> Result<AccountConfig, AutoconfigError> {
    let root = parse_tree(xml)?;
    let provider = Some(&root)
        .filter(|root| root.name == "clientConfig")
        .and_then(|root| root.child("emailProvider"))
        .ok_or(AutoconfigError::NoEmailProvider)?;
    let id = sanitize::hostname(provider.attr("id").unwrap_or_default())?;
    let display_name = provider
        .child_text("displayName")
        .filter(|name| !name.is_empty())
        .map_or(id, str::to_owned);
    let domains = read_domains(provider)?;
    let incoming = provider.children("incomingServer").map(read_incoming);
    let (incoming, incoming_alternatives) =
        first_and_rest(incoming, AutoconfigError::NoIncomingServer)?;
    let outgoing = provider.children("outgoingServer").map(read_outgoing);
    let (outgoing, outgoing_alternatives) =
        first_and_rest(outgoing, AutoconfigError::NoOutgoingServer)?;
    Ok(AccountConfig {
        incoming,
        incoming_alternatives,
        outgoing,
        outgoing_alternatives,
        identity: IdentityDraft::default(),
        source,
        display_name,
        domains,
    })
}
// ANCHOR_END: parse_client_config

/// Every `<domain>` that is a valid host name; at least one is required.
fn read_domains(provider: &Element) -> Result<Vec<String>, AutoconfigError> {
    let mut last_error = None;
    let mut domains = Vec::new();
    for domain in provider.children("domain") {
        match sanitize::hostname(domain.text()) {
            Ok(domain) => domains.push(domain),
            Err(error) => last_error = Some(error),
        }
    }
    if domains.is_empty() {
        return Err(last_error.unwrap_or(AutoconfigError::NoDomain));
    }
    Ok(domains)
}

/// The first server that was read without error, and the others after it.
fn first_and_rest(
    servers: impl Iterator<Item = Result<ServerConfig, AutoconfigError>>,
    none: AutoconfigError,
) -> Result<(ServerConfig, Vec<ServerConfig>), AutoconfigError> {
    let mut last_error = None;
    let mut usable = Vec::new();
    for server in servers {
        match server {
            Ok(server) => usable.push(server),
            Err(error) => {
                tracing::debug!(%error, "skipping a server in the config");
                last_error = Some(error);
            }
        }
    }
    let mut usable = usable.into_iter();
    match usable.next() {
        Some(first) => Ok((first, usable.collect())),
        None => Err(last_error.unwrap_or(none)),
    }
}

#[cfg(test)]
#[path = "xml_tests.rs"]
mod tests;
