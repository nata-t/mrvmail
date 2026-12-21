use super::*;

fn shape(tries: &[HostTry]) -> Vec<(Protocol, Security, u16)> {
    tries
        .iter()
        .map(|try_| (try_.protocol, try_.security, try_.port))
        .collect()
}

use Protocol::{Imap, Smtp};
use Security::{None as Plain, StartTls, Tls};

// Ported from test_autoconfigUtils.js test_getHostEntry (IMAP and SMTP;
// POP3 joins in Phase 20).
#[test]
fn test_get_host_entry() {
    assert_eq!(host_entry(Imap, StartTls, None).port, 143);
    assert_eq!(host_entry(Imap, Tls, None).port, 993);
    assert_eq!(host_entry(Imap, Plain, None).port, 143);
    assert_eq!(host_entry(Smtp, StartTls, None).port, 587);
    assert_eq!(host_entry(Smtp, Tls, None).port, 465);
    assert_eq!(host_entry(Smtp, Plain, None).port, 587);
    assert_eq!(host_entry(Smtp, Plain, Some(2525)).port, 2525);
}

// Ported from test_autoconfigUtils.js test_getIncomingTryOrder (checkImap;
// the POP3 and protocol-unknown cases join in Phase 20).
#[test]
fn test_get_incoming_try_order() {
    assert_eq!(
        shape(&incoming_try_order(None, None)),
        [(Imap, StartTls, 143), (Imap, Tls, 993), (Imap, Plain, 143)]
    );
    assert_eq!(
        shape(&incoming_try_order(Some(StartTls), None)),
        [(Imap, StartTls, 143)]
    );
    assert_eq!(
        shape(&incoming_try_order(Some(Tls), None)),
        [(Imap, Tls, 993)]
    );
    assert_eq!(
        shape(&incoming_try_order(Some(Plain), None)),
        [(Imap, Plain, 143)]
    );
    assert_eq!(
        shape(&incoming_try_order(None, Some(31337))),
        [
            (Imap, StartTls, 31337),
            (Imap, Tls, 31337),
            (Imap, Plain, 31337)
        ]
    );
    for security in [StartTls, Tls, Plain] {
        let order = incoming_try_order(Some(security), Some(31337));
        assert_eq!(shape(&order), [(Imap, security, 31337)]);
    }
}

// Ported from test_autoconfigUtils.js test_getOutgoingTryOrder
#[test]
fn test_get_outgoing_try_order() {
    assert_eq!(
        shape(&outgoing_try_order(None, None)),
        [
            (Smtp, StartTls, 587),
            (Smtp, StartTls, 25),
            (Smtp, Tls, 465),
            (Smtp, Plain, 587),
            (Smtp, Plain, 25),
        ]
    );
    assert_eq!(
        shape(&outgoing_try_order(Some(Tls), None)),
        [(Smtp, Tls, 465)]
    );
    assert_eq!(
        shape(&outgoing_try_order(None, Some(31337))),
        [
            (Smtp, StartTls, 31337),
            (Smtp, Tls, 31337),
            (Smtp, Plain, 31337)
        ]
    );
    assert_eq!(
        shape(&outgoing_try_order(Some(Tls), Some(31337))),
        [(Smtp, Tls, 31337)]
    );
    assert_eq!(
        shape(&outgoing_try_order(Some(StartTls), None)),
        [(Smtp, StartTls, 587), (Smtp, StartTls, 25)]
    );
}

#[test]
fn hosts_start_with_the_usual_subdomains() {
    assert_eq!(
        incoming_hostnames("d.test"),
        ["imap.d.test", "mail.d.test", "d.test"]
    );
    assert_eq!(
        outgoing_hostnames("d.test"),
        ["smtp.d.test", "mail.d.test", "d.test"]
    );
}

#[test]
fn tries_sort_tls_then_starttls_then_plain_keeping_host_order() {
    let hosts = ["a.test".to_owned(), "b.test".to_owned()];
    let tries = all_tries(&hosts, &outgoing_try_order(None, None), false);
    let order: Vec<(String, Security, u16)> = tries
        .iter()
        .map(|try_| (try_.host.clone(), try_.security, try_.port))
        .collect();
    let expected = [
        ("a.test", Tls, 465),
        ("b.test", Tls, 465),
        ("a.test", StartTls, 587),
        ("a.test", StartTls, 25),
        ("b.test", StartTls, 587),
        ("b.test", StartTls, 25),
        ("a.test", Plain, 587),
        ("a.test", Plain, 25),
        ("b.test", Plain, 587),
        ("b.test", Plain, 25),
    ]
    .map(|(host, security, port)| (host.to_owned(), security, port));
    assert_eq!(order, expected);
}

#[test]
fn ssl_only_drops_plain_tries() {
    let hosts = ["a.test".to_owned()];
    let tries = all_tries(&hosts, &incoming_try_order(None, None), true);
    assert_eq!(shape(&tries), [(Imap, Tls, 993), (Imap, StartTls, 143)]);
}
