//! What counts as an email address on the email step.

// ANCHOR: is_address
/// `local@domain`, where every domain label is letters, digits or inner
/// hyphens (the HTML `type="email"` rule, letting non-ASCII letters through).
pub(super) fn is_address(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    let label_ok = |label: &str| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_alphanumeric() || c == '-')
    };
    !local.is_empty()
        && !local.chars().any(char::is_whitespace)
        && !domain.contains('@')
        && domain.split('.').all(label_ok)
}
// ANCHOR_END: is_address

#[cfg(test)]
mod tests {
    use super::is_address;

    #[test]
    fn addresses_need_whole_domain_labels() {
        let good = [
            "ann@gmail.com",
            "ann.lee+tag@mail.example.co.uk",
            "ann@bücher.de",
        ];
        for email in good {
            assert!(is_address(email), "{email}");
        }
        let bad = [
            "ann@gmail.com.",
            "ann@gmail..com",
            "ann@-gmail.com",
            "ann@gmail.com-",
            "ann lee@gmail.com",
            "ann@gm@il.com",
            "@gmail.com",
            "ann@",
        ];
        for email in bad {
            assert!(!is_address(email), "{email}");
        }
    }
}
