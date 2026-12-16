use std::collections::BTreeSet;

/// Remote resources a message refers to: blocked by the frame's CSP until
/// the user allows them, and listed in the "Remote content blocked" banner.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteResources {
    /// References found (an image used twice counts twice).
    pub count: u32,
    /// Their hosts, lowercase.
    pub hosts: BTreeSet<String>,
}

impl RemoteResources {
    /// Counts `url` if it is remote (`http:`, `https:` or `//host`);
    /// returns whether it was.
    pub fn record(&mut self, url: &str) -> bool {
        let Some(host) = remote_host(url) else {
            return false;
        };
        self.count = self.count.saturating_add(1);
        self.hosts.insert(host);
        true
    }
}

/// The host of a remote URL: what follows `//`, before any path, query,
/// fragment or port, without user info.
#[must_use]
pub fn remote_host(url: &str) -> Option<String> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    let rest = ["https://", "http://", "//"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))?;
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    (!host.is_empty()).then(|| host.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_remote_urls_only() {
        let mut remote = RemoteResources::default();
        for url in [
            "https://A.example/x.png",
            "http://u:p@b.example:8080/",
            "//c.example",
            "cid:x",
            "data:image/png;base64,AA",
            "/relative",
        ] {
            remote.record(url);
        }
        assert_eq!(remote.count, 3);
        assert_eq!(
            remote.hosts.iter().map(String::as_str).collect::<Vec<_>>(),
            ["a.example", "b.example", "c.example"]
        );
    }
}
