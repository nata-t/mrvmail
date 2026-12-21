use mrv_types::{AuthMethod, Protocol, Security};

use super::*;
use crate::model::{ConfigSource, IdentityDraft};

fn server(protocol: Protocol, host: &str, username: &str) -> ServerConfig {
    ServerConfig {
        protocol,
        host: host.into(),
        port: 995,
        security: Security::Tls,
        auth: AuthMethod::Password,
        auth_alternatives: vec![],
        username: username.into(),
    }
}

fn values(email: &str) -> PlaceholderValues {
    PlaceholderValues {
        real_name: "Yamato Nadeshiko".into(),
        email: email.into(),
    }
}

/// The servers of `test_replaceVariables` (`test_autoconfigXML.js`): the
/// IMAP entry wins, the POP3 entries become alternatives once POP3 lands, so
/// here the alternative is an IMAP server on the bare domain.
fn config() -> AccountConfig {
    AccountConfig {
        incoming: server(Protocol::Imap, "imap.%EMAILDOMAIN%", "%EMAILLOCALPART%"),
        incoming_alternatives: vec![server(Protocol::Imap, "%EMAILDOMAIN%", "%EMAILADDRESS%")],
        outgoing: server(Protocol::Smtp, "smtp.example.com", "%EMAILADDRESS%"),
        outgoing_alternatives: vec![server(
            Protocol::Smtp,
            "mail.%EMAILDOMAIN%",
            "%EMAILADDRESS%",
        )],
        identity: IdentityDraft::default(),
        source: ConfigSource::Ispdb,
        display_name: "%EMAILDOMAIN% mail".into(),
        domains: vec!["example.com".into()],
    }
}

// Ported from test_autoconfigXML.js `test_replaceVariables`.
#[test]
fn test_replace_variables() {
    let mut config = config();
    replace_placeholders(&mut config, &values("yamato.nadeshiko@example.com")).unwrap();
    assert_eq!(config.incoming.username, "yamato.nadeshiko");
    assert_eq!(config.incoming.host, "imap.example.com");
    assert_eq!(config.outgoing.username, "yamato.nadeshiko@example.com");
    assert_eq!(config.outgoing.host, "smtp.example.com");
    let alternative = &config.incoming_alternatives[0];
    assert_eq!(
        (alternative.host.as_str(), alternative.username.as_str()),
        ("example.com", "yamato.nadeshiko@example.com")
    );
    assert_eq!(config.identity.real_name, "Yamato Nadeshiko");
    assert_eq!(config.identity.email, "yamato.nadeshiko@example.com");
    assert_eq!(config.display_name, "example.com mail");
}

#[test]
fn outgoing_alternatives_are_filled_too() {
    let mut config = config();
    replace_placeholders(&mut config, &values("a@example.com")).unwrap();
    assert_eq!(config.outgoing_alternatives[0].host, "mail.example.com");
    assert_eq!(config.outgoing_alternatives[0].username, "a@example.com");
}

#[test]
fn the_domain_is_lowercased_but_the_address_keeps_its_case() {
    let mut config = config();
    replace_placeholders(&mut config, &values("Ann@Example.COM")).unwrap();
    assert_eq!(config.incoming.host, "imap.example.com");
    assert_eq!(config.identity.email, "Ann@Example.COM");
}

#[test]
fn every_placeholder_works_in_every_field() {
    let mut config = config();
    config.incoming.username = "%REALNAME% <%EMAILADDRESS%>".into();
    replace_placeholders(&mut config, &values("a@example.com")).unwrap();
    assert_eq!(config.incoming.username, "Yamato Nadeshiko <a@example.com>");
}

#[test]
fn an_address_needs_exactly_one_at_with_text_on_both_sides() {
    for bad in ["", "example.com", "a@b@example.com", "@example.com", "a@"] {
        let result = replace_placeholders(&mut config(), &values(bad));
        assert!(
            matches!(result, Err(AccountsError::InvalidAddress(_))),
            "{bad:?}"
        );
    }
}

#[test]
fn an_empty_name_is_rejected() {
    let mut values = values("a@example.com");
    values.real_name.clear();
    let result = replace_placeholders(&mut config(), &values);
    assert!(matches!(result, Err(AccountsError::EmptyName)));
}
