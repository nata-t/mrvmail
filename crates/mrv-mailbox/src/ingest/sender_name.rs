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

#[cfg(test)]
mod tests {
    use super::*;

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
