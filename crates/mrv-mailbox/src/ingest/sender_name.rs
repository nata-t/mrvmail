/// The display name of the first address in a `From` value, for the list's
/// sender column: `"Doe, John" <j@x>` gives `Doe, John`. `None` when there
/// is no name (a bare address).
#[must_use]
pub fn sender_name(sender: &str) -> Option<String> {
    let (name, _) = sender.split_once('<')?;
    let name = name.trim();
    let unquoted = name
        .strip_prefix('"')
        .and_then(|n| n.strip_suffix('"'))
        .map_or(name, str::trim);
    (!unquoted.is_empty()).then(|| unquoted.replace("\\\"", "\""))
}

/// The address of the first mailbox in a `From` value: `Ann <ann@x>` and
/// `<ann@x>` both give `ann@x`. The list shows it when there is no name, as
/// Thunderbird's sender column does.
#[must_use]
pub fn bare_address(sender: &str) -> Option<String> {
    let address = match sender.split_once('<') {
        Some((_, rest)) => rest.split_once('>').map_or(rest, |(address, _)| address),
        None => sender,
    }
    .trim();
    (!address.is_empty()).then(|| address.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_addresses_lose_their_brackets() {
        assert_eq!(bare_address("<ann@x>").as_deref(), Some("ann@x"));
        assert_eq!(bare_address("Ann Lee <ann@x>").as_deref(), Some("ann@x"));
        assert_eq!(bare_address(" ann@x ").as_deref(), Some("ann@x"));
        assert_eq!(bare_address("<>"), None);
        assert_eq!(bare_address(""), None);
    }

    #[test]
    fn takes_the_name_before_the_address() {
        assert_eq!(sender_name("Ann Lee <ann@x>").as_deref(), Some("Ann Lee"));
        assert_eq!(
            sender_name("\"Doe, John\" <j@x>").as_deref(),
            Some("Doe, John")
        );
        assert_eq!(
            sender_name("\"Say \\\"hi\\\"\" <h@x>").as_deref(),
            Some("Say \"hi\"")
        );
    }

    #[test]
    fn bare_addresses_have_no_name() {
        assert_eq!(sender_name("ann@x"), None);
        assert_eq!(sender_name("<ann@x>"), None);
    }
}
