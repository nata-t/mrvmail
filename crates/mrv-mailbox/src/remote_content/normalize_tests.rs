//! The domain cases of Thunderbird's
//! `mail/test/browser/content-policy/browser_senderDomain.js`, as patterns.

use super::*;

#[test]
fn addresses_keep_the_local_part_and_lowercase_the_domain() {
    assert_eq!(
        normalize_sender_address("alice@EXAMPLE.COM"),
        "alice@example.com"
    );
    assert_eq!(
        normalize_sender_address("Alice@example.com"),
        "Alice@example.com"
    );
    assert_eq!(
        normalize_sender_address("alice@bücher.example"),
        "alice@xn--bcher-kva.example"
    );
    assert_eq!(
        normalize_sender_address("alice*test@example.com"),
        "alice*test@example.com"
    );
    assert_eq!(normalize_sender_address("no-at-sign"), "no-at-sign");
}

#[test]
fn domains_are_ace_lowercase_and_valid() {
    assert_eq!(
        normalize_sender_domain("Bücher.Example").unwrap(),
        "xn--bcher-kva.example"
    );
    assert_eq!(
        normalize_sender_domain("news.example.com").unwrap(),
        "news.example.com"
    );
    for bad in [
        "-bad.example",
        "bad-.example",
        "a..example",
        "",
        "under_score.example",
    ] {
        assert!(normalize_sender_domain(bad).is_err(), "{bad}");
    }
    let long = format!("{}.example", "a".repeat(250));
    assert!(normalize_sender_domain(&long).is_err());
}

#[test]
fn public_suffixes_are_refused() {
    for suffix in ["com", "co.uk", "github.io"] {
        assert!(normalize_sender_domain(suffix).is_err(), "{suffix}");
    }
    assert_eq!(
        normalize_sender_domain("example.co.uk").unwrap(),
        "example.co.uk"
    );
    assert_eq!(normalize_sender_domain("127.0.0.1").unwrap(), "127.0.0.1");
}

#[test]
fn patterns_go_from_the_address_up_to_the_registrable_domain() {
    assert_eq!(
        sender_patterns("bob@deep.news.example.com"),
        [
            "bob@deep.news.example.com",
            "@deep.news.example.com",
            "@news.example.com",
            "@example.com"
        ]
    );
    assert_eq!(
        sender_patterns("alice@EXAMPLE.COM"),
        ["alice@example.com", "@example.com"]
    );
    assert_eq!(
        sender_patterns("alice@example.co.uk"),
        ["alice@example.co.uk", "@example.co.uk"]
    );
    assert_eq!(
        sender_patterns("alice@bücher.example"),
        ["alice@xn--bcher-kva.example", "@xn--bcher-kva.example"]
    );
    // "example.com.evil.invalid" never yields "@example.com".
    assert!(
        !sender_patterns("alice@example.com.evil.invalid").contains(&"@example.com".to_owned())
    );
    assert_eq!(
        sender_patterns("a@127.0.0.1"),
        ["a@127.0.0.1", "@127.0.0.1"]
    );
}
