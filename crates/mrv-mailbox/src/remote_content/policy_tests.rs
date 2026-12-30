//! One test per branch of `decide`, plus the sender cases of Thunderbird's
//! `browser_senderDomain.js` (with remote content blocked globally, the
//! default).

use std::collections::HashMap;

use mrv_store::RemoteAction::{Allow, Deny};

use super::*;

fn meta(sender: &str) -> RemoteMeta {
    RemoteMeta {
        sender: Some(sender.to_owned()),
        ..RemoteMeta::default()
    }
}

fn with(perms: &[(&str, RemoteAction)]) -> impl Fn(&str) -> Option<RemoteAction> {
    let map: HashMap<String, RemoteAction> =
        perms.iter().map(|(p, a)| ((*p).to_owned(), *a)).collect();
    move |pattern: &str| map.get(pattern).copied()
}

fn blocked() -> RemoteDecision {
    RemoteDecision::Blocked {
        trusted_hosts: Vec::new(),
    }
}

#[test]
fn the_message_policy_allows_first() {
    let m = RemoteMeta {
        message_policy: Some(POLICY_ALLOW),
        ..meta("a@example.com")
    };
    assert_eq!(
        decide(&m, &with(&[("a@example.com", Deny)])),
        RemoteDecision::Allowed
    );
}

#[test]
fn show_once_allows_for_the_session() {
    let m = RemoteMeta {
        allowed_this_session: true,
        ..meta("a@example.com")
    };
    assert_eq!(decide(&m, &with(&[])), RemoteDecision::Allowed);
}

#[test]
fn trusted_domains_open_only_their_hosts() {
    let m = RemoteMeta {
        trusted_domains: vec!["cdn.example".into()],
        ..meta("a@example.com")
    };
    assert_eq!(
        decide(&m, &with(&[])),
        RemoteDecision::Blocked {
            trusted_hosts: vec!["cdn.example".into()]
        }
    );
}

#[test]
fn with_no_permission_it_is_blocked_and_recorded_once() {
    let m = meta("a@example.com");
    let decision = decide(&m, &with(&[]));
    assert_eq!(decision, blocked());
    assert!(records_block(&m, &decision));
    let already = RemoteMeta {
        message_policy: Some(POLICY_BLOCK),
        ..m
    };
    assert!(!records_block(&already, &decide(&already, &with(&[]))));
    assert!(!records_block(
        &RemoteMeta::default(),
        &RemoteDecision::Allowed
    ));
}

/// One case: the sender, the stored permissions, whether content loads.
type SenderCase = (&'static str, &'static [(&'static str, RemoteAction)], bool);

/// `browser_senderDomain.js`, with remote content blocked by default.
const SENDER_CASES: [SenderCase; 16] = [
    ("alice@example.com", &[("@example.com", Allow)], true),
    ("bob@news.example.com", &[("@example.com", Allow)], true),
    ("alice@EXAMPLE.COM", &[("@example.com", Allow)], true),
    (
        "alice@bücher.example",
        &[("@xn--bcher-kva.example", Allow)],
        true,
    ),
    (
        "alice@xn--bcher-kva.example",
        &[("@xn--bcher-kva.example", Deny)],
        false,
    ),
    (
        "alice@example.com",
        &[("@example.com", Deny), ("alice@example.com", Allow)],
        true,
    ),
    (
        "alice@example.com",
        &[("@example.com", Allow), ("alice@example.com", Deny)],
        false,
    ),
    (
        "alice@EXAMPLE.COM",
        &[("@example.com", Allow), ("alice@example.com", Deny)],
        false,
    ),
    (
        "alice@bücher.example",
        &[
            ("@xn--bcher-kva.example", Allow),
            ("alice@xn--bcher-kva.example", Deny),
        ],
        false,
    ),
    (
        "Alice@example.com",
        &[("@example.com", Allow), ("alice@example.com", Deny)],
        true,
    ),
    (
        "alice*test@example.com",
        &[("alice*test@example.com", Allow)],
        true,
    ),
    ("bob@example.com", &[("*@example.com", Allow)], false),
    (
        "bob@deep.news.example.com",
        &[("@example.com", Allow), ("@news.example.com", Deny)],
        false,
    ),
    (
        "bob@deep.news.example.com",
        &[("@example.com", Deny), ("@news.example.com", Allow)],
        true,
    ),
    (
        "alice@example.com.evil.invalid",
        &[("@example.com", Allow)],
        false,
    ),
    ("alice@example.co.uk", &[("@co.uk", Allow)], false),
];

#[test]
fn sender_domain_cases() {
    for (sender, perms, loads) in SENDER_CASES {
        let decision = decide(&meta(sender), &with(perms));
        assert_eq!(
            decision == RemoteDecision::Allowed,
            loads,
            "{sender} {perms:?}"
        );
    }
}

// Settings → Privacy → "Load remote content": every message loads, except
// a sender the user set to Block.
#[test]
fn load_all_allows_everyone_but_a_blocked_sender() {
    let m = RemoteMeta {
        load_all: true,
        ..meta("news@example.org")
    };
    assert_eq!(decide(&m, &with(&[])), RemoteDecision::Allowed);
    assert!(!records_block(&m, &decide(&m, &with(&[]))));
    let denied = with(&[("@example.org", Deny)]);
    assert_eq!(decide(&m, &denied), blocked());
    assert_eq!(
        decide(&meta("news@example.org"), &with(&[])),
        blocked(),
        "off by default"
    );
}
