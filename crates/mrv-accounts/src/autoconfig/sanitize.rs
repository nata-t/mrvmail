//! Checks on values read from a config file (`InputSanitizer.sys.mjs`).

use std::net::IpAddr;

use super::AutoconfigError;

// ANCHOR: hostname
/// A trimmed host name, lowercased; or a placeholder pattern such as
/// `imap.%EMAILDOMAIN%`, kept as it is (`InputSanitizer.hostname`).
///
/// # Errors
///
/// [`AutoconfigError::InvalidHostname`] for anything else.
pub fn hostname(unchecked: &str) -> Result<String, AutoconfigError> {
    let text = unchecked.trim();
    if is_placeholder_pattern(text) {
        return Ok(text.to_owned());
    }
    if text.parse::<IpAddr>().is_ok() || is_legal_hostname(text) {
        return Ok(text.to_lowercase());
    }
    Err(AutoconfigError::InvalidHostname(unchecked.to_owned()))
}
// ANCHOR_END: hostname

/// A port from 1 to 65535, read the way `parseInt` reads ("587abc" is 587)
/// (`InputSanitizer.integerRange(value, 1, 65535)`).
///
/// # Errors
///
/// [`AutoconfigError::InvalidPort`] without leading digits or out of range.
pub fn port(unchecked: &str) -> Result<u16, AutoconfigError> {
    let invalid = || AutoconfigError::InvalidPort(unchecked.to_owned());
    let text = unchecked.trim_start();
    let digits = text.strip_prefix('+').unwrap_or(text);
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let number: u64 = digits[..end].parse().map_err(|_| invalid())?;
    u16::try_from(number)
        .ok()
        .filter(|&port| port != 0)
        .ok_or_else(invalid)
}

/// RFC 1123 host names (`isLegalHostName`): labels of letters, digits and
/// inner hyphens, at most 63 characters each, 255 in all, one optional
/// final dot.
fn is_legal_hostname(text: &str) -> bool {
    let name = text.strip_suffix('.').unwrap_or(text);
    !name.is_empty() && text.len() <= 255 && name.split('.').all(is_legal_label)
}

fn is_legal_label(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !label.starts_with('-')
        && !label.ends_with('-')
}

/// `^[a-zA-Z0-9\-\.]*(%[A-Z0-9]+%[a-zA-Z0-9\-\.]*)+$`: host characters with at
/// least one `%NAME%` placeholder.
fn is_placeholder_pattern(text: &str) -> bool {
    let parts: Vec<&str> = text.split('%').collect();
    // Odd parts are placeholder names: "a%X%b" splits into ["a", "X", "b"].
    parts.len() >= 3
        && parts.len() % 2 == 1
        && parts.iter().enumerate().all(|(index, part)| {
            if index % 2 == 1 {
                !part.is_empty()
                    && part
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            } else {
                part.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_names_are_trimmed_and_lowercased() {
        assert_eq!(hostname(" IMAP.Example.COM ").unwrap(), "imap.example.com");
        assert_eq!(hostname("192.0.2.7").unwrap(), "192.0.2.7");
        assert_eq!(hostname("mail.example.com.").unwrap(), "mail.example.com.");
    }

    #[test]
    fn placeholder_patterns_pass_unchanged() {
        assert_eq!(hostname("%EMAILDOMAIN%").unwrap(), "%EMAILDOMAIN%");
        assert_eq!(
            hostname("imap.%EMAILDOMAIN%").unwrap(),
            "imap.%EMAILDOMAIN%"
        );
        assert!(hostname("imap.%emaildomain%").is_err());
        assert!(hostname("%%").is_err());
    }

    #[test]
    fn bad_host_names_are_rejected() {
        for bad in [
            "",
            "  ",
            "-bad.example",
            "bad-.example",
            "a b.example",
            "a..b",
        ] {
            assert!(hostname(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn ports_are_read_like_parse_int() {
        assert_eq!(port("993").unwrap(), 993);
        assert_eq!(port(" 587abc").unwrap(), 587);
        for bad in ["", "abc", "0", "65536", "-1"] {
            assert!(port(bad).is_err(), "{bad:?}");
        }
    }
}
