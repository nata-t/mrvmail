use std::net::IpAddr;

// ANCHOR: registrable_domain
/// The registrable domain of `host`: its public suffix plus one label, such
/// as `bbc.co.uk` for `mail.bbc.co.uk` (`Services.eTLD.getBaseDomainFromHost`).
/// `None` for an IP address or a name that is itself a public suffix.
#[must_use]
pub fn registrable_domain(host: &str) -> Option<String> {
    let host = normalized(host);
    if host.parse::<IpAddr>().is_ok() {
        return None;
    }
    psl::domain_str(&host).map(str::to_owned)
}
// ANCHOR_END: registrable_domain

/// `host` without its first label, unless `host` is already a registrable
/// domain: `mail.protection.outlook.com` for
/// `example-com.mail.protection.outlook.com`, `None` for `outlook.com`
/// (`Services.eTLD.getNextSubDomain`, which throws there).
#[must_use]
pub fn next_subdomain(host: &str) -> Option<String> {
    let host = normalized(host);
    let base = registrable_domain(&host)?;
    if host == base {
        return None;
    }
    host.split_once('.').map(|(_, parent)| parent.to_owned())
}

/// Lowercase, without the root's trailing dot.
fn normalized(host: &str) -> String {
    host.trim().trim_end_matches('.').to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registrable_domain_follows_the_public_suffix_list() {
        assert_eq!(
            registrable_domain("mail.bbc.co.uk").as_deref(),
            Some("bbc.co.uk")
        );
        assert_eq!(
            registrable_domain("bbc.co.uk").as_deref(),
            Some("bbc.co.uk")
        );
        assert_eq!(registrable_domain("co.uk"), None);
        assert_eq!(
            registrable_domain("MX.Example.COM.").as_deref(),
            Some("example.com")
        );
        assert_eq!(registrable_domain("127.0.0.1"), None);
    }

    #[test]
    fn an_unknown_suffix_counts_as_one_label() {
        assert_eq!(
            registrable_domain("many.subdomains.of.test.test").as_deref(),
            Some("test.test")
        );
    }

    #[test]
    fn the_next_subdomain_drops_the_first_label() {
        assert_eq!(
            next_subdomain("many.subdomains.of.test.test").as_deref(),
            Some("subdomains.of.test.test")
        );
        assert_eq!(
            next_subdomain("a.b.bbc.co.uk").as_deref(),
            Some("b.bbc.co.uk")
        );
        assert_eq!(next_subdomain("mx.bbc.co.uk").as_deref(), Some("bbc.co.uk"));
        assert_eq!(next_subdomain("bbc.co.uk"), None);
        assert_eq!(next_subdomain("test.test"), None);
    }
}
