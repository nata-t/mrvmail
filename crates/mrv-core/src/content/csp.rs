use mrv_mailbox::RemoteDecision;

/// The directives that may load content: blocked ones list only `mrv:`
/// and `data:`, and remote sources are added when allowed.
const LOADING: [&str; 4] = ["img-src", "font-src", "media-src", "style-src"];

// ANCHOR: csp_for
/// The Content-Security-Policy of one message body (decision 0010):
/// nothing loads or runs except the height reporter (by its hash), inline
/// styles, and `mrv:` or `data:` images, fonts and media. When remote
/// content is allowed, `https:` and `http:` join the loading directives;
/// trusted domains add only their own hosts and subdomains.
#[must_use]
pub fn csp_for(decision: &RemoteDecision, reporter_hash: &str) -> String {
    let remote = remote_sources(decision);
    let mut directives = vec![
        "default-src 'none'".to_owned(),
        format!("script-src 'sha256-{reporter_hash}'"),
    ];
    for directive in LOADING {
        let base = if directive == "style-src" {
            "'unsafe-inline'"
        } else {
            "mrv: data:"
        };
        directives.push(
            std::iter::once(format!("{directive} {base}"))
                .chain(remote.iter().cloned())
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    directives.extend(
        [
            "frame-src 'none'",
            "form-action 'none'",
            "base-uri 'none'",
            "connect-src 'none'",
        ]
        .map(str::to_owned),
    );
    directives.join("; ")
}
// ANCHOR_END: csp_for

/// The network sources a decision opens: everything, or only the trusted
/// hosts and their subdomains (`MsgHostDomainIsTrusted`).
fn remote_sources(decision: &RemoteDecision) -> Vec<String> {
    match decision {
        RemoteDecision::Allowed => vec!["https:".to_owned(), "http:".to_owned()],
        RemoteDecision::Blocked { trusted_hosts } => trusted_hosts
            .iter()
            .filter(|host| is_host(host))
            .flat_map(|host| {
                [
                    format!("https://{host}"),
                    format!("http://{host}"),
                    format!("https://*.{host}"),
                    format!("http://*.{host}"),
                ]
            })
            .collect(),
    }
}

/// A host name only: nothing that could end the directive or add a source.
fn is_host(host: &str) -> bool {
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "abc=";

    #[test]
    fn blocked_loads_only_local_content() {
        let csp = csp_for(&RemoteDecision::default(), HASH);
        assert_eq!(
            csp,
            "default-src 'none'; script-src 'sha256-abc='; img-src mrv: data:; font-src mrv: data:; \
             media-src mrv: data:; style-src 'unsafe-inline'; frame-src 'none'; form-action 'none'; \
             base-uri 'none'; connect-src 'none'"
        );
        assert!(!csp.contains("http"));
    }

    #[test]
    fn allowed_adds_the_web_to_loading_directives_only() {
        let csp = csp_for(&RemoteDecision::Allowed, HASH);
        for directive in [
            "img-src mrv: data: https: http:",
            "font-src mrv: data: https: http:",
            "media-src mrv: data: https: http:",
            "style-src 'unsafe-inline' https: http:",
        ] {
            assert!(csp.contains(directive), "{directive} in {csp}");
        }
        assert!(csp.contains("script-src 'sha256-abc=';") && csp.contains("connect-src 'none'"));
    }

    #[test]
    fn trusted_domains_add_their_hosts_and_subdomains_only() {
        let decision = RemoteDecision::Blocked {
            trusted_hosts: vec!["cdn.example".into(), "bad; script-src *".into()],
        };
        let csp = csp_for(&decision, HASH);
        assert!(
            csp.contains(
                "img-src mrv: data: https://cdn.example http://cdn.example https://*.cdn.example http://*.cdn.example;"
            ),
            "{csp}"
        );
        assert!(
            !csp.contains("bad") && !csp.contains("script-src *"),
            "{csp}"
        );
    }
}
