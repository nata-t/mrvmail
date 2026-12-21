use mrv_types::{Protocol, Security};

use super::HostTry;

/// The standard port for a protocol and encryption (`IMAP_PORTS`,
/// `SMTP_PORTS`).
#[must_use]
pub fn default_port(protocol: Protocol, security: Security) -> u16 {
    match (protocol, security) {
        (Protocol::Imap, Security::Tls) => 993,
        (Protocol::Imap, _) => 143,
        (Protocol::Smtp, Security::Tls) => 465,
        (Protocol::Smtp, _) => 587,
    }
}

/// One try without a host; `None` takes the standard port (`getHostEntry`).
#[must_use]
pub fn host_entry(protocol: Protocol, security: Security, port: Option<u16>) -> HostTry {
    let port = port.unwrap_or_else(|| default_port(protocol, security));
    HostTry::new(protocol, security, port)
}

// ANCHOR: try_order
/// The incoming tries for a host (`getIncomingTryOrder`, IMAP only): the
/// given encryption alone, or STARTTLS, TLS, then plain.
#[must_use]
pub fn incoming_try_order(security: Option<Security>, port: Option<u16>) -> Vec<HostTry> {
    // TODO(phase-20.5.1): POP3 tries, and choosing POP3 for `pop.`/`pop3.` hosts.
    let entry = |security| host_entry(Protocol::Imap, security, port);
    match security {
        Some(security) => vec![entry(security)],
        None => vec![
            entry(Security::StartTls),
            entry(Security::Tls),
            entry(Security::None),
        ],
    }
}

/// The outgoing tries for a host (`getOutgoingTryOrder`): with nothing
/// known, STARTTLS on 587 and 25, TLS on 465, then plain on 587 and 25.
#[must_use]
pub fn outgoing_try_order(security: Option<Security>, port: Option<u16>) -> Vec<HostTry> {
    let entry = |security, port| host_entry(Protocol::Smtp, security, port);
    match (security, port) {
        (None, None) => vec![
            entry(Security::StartTls, None),
            entry(Security::StartTls, Some(25)),
            entry(Security::Tls, None),
            entry(Security::None, None),
            entry(Security::None, Some(25)),
        ],
        (None, Some(port)) => [Security::StartTls, Security::Tls, Security::None]
            .map(|security| entry(security, Some(port)))
            .to_vec(),
        (Some(Security::Tls), None) => vec![entry(Security::Tls, None)],
        (Some(security), None) => vec![entry(security, None), entry(security, Some(25))],
        (Some(security), Some(port)) => vec![entry(security, Some(port))],
    }
}
// ANCHOR_END: try_order

/// The incoming host names to try (`IncomingHostDetector._hostnamesToTry`).
#[must_use]
pub fn incoming_hostnames(domain: &str) -> Vec<String> {
    vec![
        format!("imap.{domain}"),
        format!("mail.{domain}"),
        domain.to_owned(),
    ]
}

/// The outgoing host names to try (`OutgoingHostDetector._hostnamesToTry`).
#[must_use]
pub fn outgoing_hostnames(domain: &str) -> Vec<String> {
    vec![
        format!("smtp.{domain}"),
        format!("mail.{domain}"),
        domain.to_owned(),
    ]
}

// ANCHOR: sort_tries
/// Sorts encrypted tries before plain ones and TLS before STARTTLS, keeping
/// the host and port order otherwise (`sortTriesByPreference`; the sort is
/// stable).
pub fn sort_tries_by_preference(tries: &mut [HostTry]) {
    tries.sort_by_key(|try_| match try_.security {
        Security::Tls => 0,
        Security::StartTls => 1,
        Security::None => 2,
    });
}
// ANCHOR_END: sort_tries

/// Every host with every entry, in preference order; plain tries are left
/// out when `ssl_only` (`HostDetector.start`, `guess.sslOnly`).
#[must_use]
pub fn all_tries(hosts: &[String], entries: &[HostTry], ssl_only: bool) -> Vec<HostTry> {
    let mut tries: Vec<HostTry> = hosts
        .iter()
        .flat_map(|host| entries.iter().map(|entry| entry.clone().on(host)))
        .filter(|try_| !(ssl_only && try_.security == Security::None))
        .collect();
    sort_tries_by_preference(&mut tries);
    tries
}

#[cfg(test)]
#[path = "try_order_tests.rs"]
mod tests;
