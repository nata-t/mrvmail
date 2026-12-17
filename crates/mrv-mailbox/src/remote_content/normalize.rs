//! Sender addresses and domains as permissions store them, after
//! Thunderbird's `RemoteContentUtils.normalizeSenderAddress` and
//! `normalizeSenderDomain` (`TB/mail/modules/RemoteContentUtils.sys.mjs`).

use std::net::IpAddr;

/// The longest domain DNS allows, in bytes.
const MAX_DOMAIN: usize = 253;

/// A domain a permission can't name: not a valid host, or a public suffix
/// such as `co.uk` (allowing it would allow half the internet).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a sender domain: {0}")]
pub struct InvalidDomain(pub String);

// ANCHOR: normalize
/// `alice@Bücher.Example` → `alice@xn--bcher-kva.example`: the domain is
/// lowercase ACE; the local part keeps its case, as Thunderbird keeps it.
/// An address with no `@`, or a domain that won't convert, stays as it is.
#[must_use]
pub fn normalize_sender_address(address: &str) -> String {
    let Some(at) = address.rfind('@') else {
        return address.to_owned();
    };
    match idna::domain_to_ascii(&address[at + 1..]) {
        Ok(domain) => format!("{}{}", &address[..=at], domain.to_ascii_lowercase()),
        Err(_) => address.to_owned(),
    }
}

/// A domain for a permission: lowercase ACE, every label valid, at most
/// 253 bytes, and not a public suffix. IP addresses pass as they are.
///
/// # Errors
///
/// [`InvalidDomain`] for anything a permission can't name.
pub fn normalize_sender_domain(domain: &str) -> Result<String, InvalidDomain> {
    let invalid = || InvalidDomain(domain.to_owned());
    let ascii = idna::domain_to_ascii(domain)
        .map_err(|_| invalid())?
        .to_ascii_lowercase();
    if is_ip(&ascii) {
        return Ok(ascii);
    }
    if ascii.len() > MAX_DOMAIN || !ascii.split('.').all(valid_label) {
        return Err(invalid());
    }
    if is_public_suffix(&ascii) {
        return Err(invalid());
    }
    Ok(ascii)
}
// ANCHOR_END: normalize

fn is_ip(host: &str) -> bool {
    host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok()
}

/// `^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$`, as in `normalizeSenderDomain`.
fn valid_label(label: &str) -> bool {
    let bytes = label.as_bytes();
    let edge = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    (1..=63).contains(&bytes.len())
        && edge(bytes.first())
        && edge(bytes.last())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// Whether `domain` is itself a known public suffix (`com`, `co.uk`).
#[must_use]
pub fn is_public_suffix(domain: &str) -> bool {
    psl::suffix(domain.as_bytes())
        .is_some_and(|s| s.is_known() && s.as_bytes() == domain.as_bytes())
}

/// Whether `domain` is a suffix by the list's rules, known or by default.
fn is_any_suffix(domain: &str) -> bool {
    psl::suffix(domain.as_bytes()).is_some_and(|s| s.as_bytes() == domain.as_bytes())
}

// ANCHOR: sender_patterns
/// The permission patterns that apply to a sender, most specific first
/// (`GetRemoteContentPermissionForSender`): the address, then `@domain`
/// and each parent domain, stopping before the public suffix.
#[must_use]
pub fn sender_patterns(address: &str) -> Vec<String> {
    let address = normalize_sender_address(address);
    let mut patterns = vec![address.clone()];
    let Some((_, domain)) = address.rsplit_once('@') else {
        return patterns;
    };
    if is_ip(domain) {
        patterns.push(format!("@{domain}"));
        return patterns;
    }
    let mut rest = domain;
    // `GetNextSubDomain` stops at the registrable domain; an unknown top
    // level (`.example`) counts as a suffix there, as the default rule says.
    while let Ok(normalized) = normalize_sender_domain(rest) {
        if is_any_suffix(&normalized) {
            break;
        }
        patterns.push(format!("@{normalized}"));
        match rest.split_once('.') {
            Some((_, parent)) => rest = parent,
            None => break,
        }
    }
    patterns
}
// ANCHOR_END: sender_patterns

#[cfg(test)]
#[path = "normalize_tests.rs"]
mod tests;
