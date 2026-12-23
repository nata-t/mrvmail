//! One `<incomingServer>` or `<outgoingServer>` of a config file
//! (`readFromXML`, `readAuthentication`).

use mrv_types::{AuthMethod, Protocol, Security};

use super::xml_tree::Element;
use super::{AutoconfigError, sanitize};
use crate::model::ServerConfig;
use crate::oauth::host_details;

/// `<authentication>` values for incoming servers. GSSAPI and NTLM aren't
/// supported, so a server that offers only those is skipped.
const INCOMING_AUTH: &[(&str, AuthMethod)] = &[
    ("password-cleartext", AuthMethod::Password),
    ("plain", AuthMethod::Password),
    ("password-encrypted", AuthMethod::CramMd5),
    ("secure", AuthMethod::CramMd5),
    ("OAuth2", AuthMethod::OAuth2),
];

/// Outgoing servers also accept "no login": an open relay, a server inside
/// the network, or SMTP after POP.
const OUTGOING_AUTH: &[(&str, AuthMethod)] = &[
    ("none", AuthMethod::None),
    ("client-IP-address", AuthMethod::None),
    ("smtp-after-pop", AuthMethod::None),
    ("password-cleartext", AuthMethod::Password),
    ("plain", AuthMethod::Password),
    ("password-encrypted", AuthMethod::CramMd5),
    ("secure", AuthMethod::CramMd5),
    ("OAuth2", AuthMethod::OAuth2),
];

/// An IMAP `<incomingServer>`. A missing port is left 0 for the user or
/// guessing to fill in.
pub(super) fn read_incoming(server: &Element) -> Result<ServerConfig, AutoconfigError> {
    let kind = server.attr("type").unwrap_or_default();
    if kind != "imap" {
        return Err(AutoconfigError::UnsupportedProtocol(kind.to_owned()));
    }
    let host = sanitize::hostname(server.child_text("hostname").unwrap_or_default())?;
    let port = server.child_text("port").map(sanitize::port).transpose()?;
    let username = server.child_text("username").unwrap_or_default().to_owned();
    let security = read_security(server)?;
    let auth = read_auth(server, (&host, Protocol::Imap), INCOMING_AUTH)?;
    Ok(ServerConfig {
        protocol: Protocol::Imap,
        host,
        port: port.unwrap_or(0),
        security,
        auth,
        auth_alternatives: Vec::new(),
        username,
    })
}

/// An SMTP `<outgoingServer>`; its host and port are required.
pub(super) fn read_outgoing(server: &Element) -> Result<ServerConfig, AutoconfigError> {
    let kind = server.attr("type").unwrap_or_default();
    if kind != "smtp" {
        return Err(AutoconfigError::UnsupportedProtocol(kind.to_owned()));
    }
    let host = sanitize::hostname(server.child_text("hostname").unwrap_or_default())?;
    let port = sanitize::port(server.child_text("port").unwrap_or_default())?;
    let security = read_security(server)?;
    let auth = read_auth(server, (&host, Protocol::Smtp), OUTGOING_AUTH)?;
    let username = server.child_text("username").unwrap_or_default().to_owned();
    Ok(ServerConfig {
        protocol: Protocol::Smtp,
        host,
        port,
        security,
        auth,
        auth_alternatives: Vec::new(),
        username,
    })
}

/// The first `<socketType>` we support.
fn read_security(server: &Element) -> Result<Security, AutoconfigError> {
    server
        .children("socketType")
        .find_map(|socket| match socket.text() {
            "plain" => Some(Security::None),
            "SSL" => Some(Security::Tls),
            "STARTTLS" => Some(Security::StartTls),
            _ => None,
        })
        .ok_or(AutoconfigError::NoSocketType)
}

// ANCHOR: read_auth
/// The first `<authentication>` value we support. `OAuth2` counts only when we
/// have an OAuth app for the host; otherwise the next value is tried
/// (`readAuthentication`).
fn read_auth(
    server: &Element,
    (host, protocol): (&str, Protocol),
    mapping: &[(&str, AuthMethod)],
) -> Result<AuthMethod, AutoconfigError> {
    let mut last_error = AutoconfigError::NoAuthMethod;
    for value in server.children("authentication").map(Element::text) {
        match mapping.iter().find(|(name, _)| *name == value) {
            Some((_, AuthMethod::OAuth2)) if host_details(host, protocol).is_none() => {
                last_error = AutoconfigError::NoOAuthProvider {
                    host: host.to_owned(),
                };
            }
            Some((_, method)) => return Ok(*method),
            None => last_error = AutoconfigError::UnsupportedAuth(value.to_owned()),
        }
    }
    Err(last_error)
}
// ANCHOR_END: read_auth
