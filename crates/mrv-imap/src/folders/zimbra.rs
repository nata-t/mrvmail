//! `nsImapProtocol::GetListSubscribedIsBrokenOnServer`: some Zimbra versions
//! answer `LIST (SUBSCRIBED)` wrongly, so their subscriptions come from LSUB.

/// `true` for Zimbra before 7.2.3, and 8.0.0 up to 8.0.3, read from the
/// server's ID list (`imap.server_id`).
#[must_use]
pub fn list_subscribed_is_broken(server_id: &str) -> bool {
    let lower = server_id.to_ascii_lowercase();
    if !lower.contains("\"name\" \"zimbra\"") {
        return false;
    }
    let Some(version) = value_after(&lower, "\"version\" \"") else {
        return false;
    };
    let version = numbers(version);
    version < (7, 2, 3) || ((8, 0, 0)..(8, 0, 3)).contains(&version)
}

fn value_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    Some(&rest[..rest.find('"')?])
}

/// `7.2.3_GA_2790` → (7, 2, 3); missing parts are 0.
fn numbers(version: &str) -> (u32, u32, u32) {
    let mut parts = version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .map(|p| p.parse().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

#[cfg(test)]
mod tests {
    use super::list_subscribed_is_broken;

    // The versions test_listSubscribed.js runs through.
    #[test]
    fn broken_zimbra_versions() {
        let id = |version: &str| {
            format!(
                "(\"NAME\" \"Zimbra\" \"VERSION\" \"{version}_GA_2790\" \"RELEASE\" \"20121010\")"
            )
        };
        let broken: Vec<bool> = ["6.3.1", "7.2.2", "7.2.3", "8.0.2", "8.0.3", "9.0.0"]
            .iter()
            .map(|v| list_subscribed_is_broken(&id(v)))
            .collect();
        assert_eq!(broken, [true, true, false, true, false, false]);
        assert!(!list_subscribed_is_broken("(\"name\" \"Dovecot\")"));
    }
}
