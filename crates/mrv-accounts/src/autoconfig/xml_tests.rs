use mrv_types::{AuthMethod, Protocol, Security};

use super::*;

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../../mrv-testkit/fixtures/autoconfig/", $name))
    };
}

fn parse(xml: &str) -> Result<AccountConfig, AutoconfigError> {
    parse_client_config(xml, ConfigSource::Ispdb)
}

fn auths(servers: &[ServerConfig]) -> Vec<AuthMethod> {
    servers.iter().map(|server| server.auth).collect()
}

// Ported from test_autoconfigXML.js test_readFromXML_config1. The POP3
// server (5.) is skipped until Phase 20, so no incoming alternative is left.
#[test]
fn test_read_from_xml_config1() {
    let config = parse(fixture!("readFromXML_config1.xml")).unwrap();
    assert_eq!(config.display_name, "Example");
    assert!(config.domains.contains(&"example.com".to_owned()));
    let incoming = &config.incoming;
    assert_eq!(
        (
            incoming.host.as_str(),
            incoming.protocol,
            incoming.security,
            incoming.auth
        ),
        (
            "imapmail.example.com",
            Protocol::Imap,
            Security::Tls,
            AuthMethod::Password
        )
    );
    assert_eq!(config.incoming_alternatives.len(), 0);
    let outgoing = &config.outgoing;
    assert_eq!(
        (
            outgoing.host.as_str(),
            outgoing.port,
            outgoing.security,
            outgoing.auth
        ),
        (
            "smtpout.example.com",
            587,
            Security::StartTls,
            AuthMethod::None
        )
    );
    assert_eq!(outgoing.protocol, Protocol::Smtp);
    assert_eq!(outgoing.username, "%EMAILADDRESS%");
    assert_eq!(config.outgoing_alternatives.len(), 0);
}

// Ported from test_autoconfigXML.js test_unsupported_OAuth_with_alternative_auth
#[test]
fn test_unsupported_oauth_with_alternative_auth() {
    let config = parse(fixture!("unsupported_OAuth_with_alternative_auth.xml")).unwrap();
    assert_eq!(config.incoming.auth, AuthMethod::Password);
    assert_eq!(config.outgoing.auth, AuthMethod::Password);
}

// Ported from test_autoconfigXML.js test_unsupported_OAuth_with_alternative_servers
#[test]
fn test_unsupported_oauth_with_alternative_servers() {
    let config = parse(fixture!("unsupported_OAuth_with_alternative_servers.xml")).unwrap();
    assert_eq!(config.incoming.host, "imap-legacy.domain.example");
    assert_eq!(config.incoming.auth, AuthMethod::Password);
    assert_eq!(config.outgoing.host, "smtp-legacy.domain.example");
    assert_eq!(config.outgoing.auth, AuthMethod::Password);
}

// Ported from test_autoconfigXML.js test_unsupported_OAuth_without_alternatives
#[test]
fn test_unsupported_oauth_without_alternatives() {
    let error = parse(fixture!("unsupported_OAuth_without_alternatives.xml")).unwrap_err();
    assert!(
        matches!(&error, AutoconfigError::NoOAuthProvider { host } if host == "imap.domain.example"),
        "{error:?}"
    );
}

// Ported from test_autoconfigXML.js test_supported_OAuth
#[test]
#[ignore = "needs the OAuth provider table (phase 7.2.1) to know mochi.test"]
fn test_supported_oauth() {
    let config = parse(fixture!("supported_OAuth.xml")).unwrap();
    assert_eq!(config.incoming.auth, AuthMethod::OAuth2);
    assert_eq!(config.outgoing.auth, AuthMethod::OAuth2);
}

// Ported from test_autoconfigXML.js test_supported_OAuth_in_alternative_servers
#[test]
#[ignore = "needs the OAuth provider table (phase 7.2.1) to know mochi.test"]
fn test_supported_oauth_in_alternative_servers() {
    let config = parse(fixture!("supported_OAuth_in_alternative_servers.xml")).unwrap();
    assert_eq!(config.incoming_alternatives[0].host, "mochi.test");
    assert_eq!(config.incoming_alternatives[0].auth, AuthMethod::OAuth2);
    assert_eq!(config.outgoing_alternatives[0].host, "mochi.test");
    assert_eq!(config.outgoing_alternatives[0].auth, AuthMethod::OAuth2);
}

#[test]
fn oauth_for_an_unknown_host_is_skipped_in_alternatives() {
    let config = parse(fixture!("supported_OAuth_in_alternative_servers.xml")).unwrap();
    assert_eq!(config.incoming.host, "imap.domain.example");
    assert_eq!(config.incoming_alternatives.len(), 0);
    assert_eq!(config.outgoing_alternatives.len(), 0);
}

// Ported from test_autoconfigXML.js test_supported_auth_methods_for_incoming_server.
// GSSAPI and NTLM aren't supported, so those two servers are skipped too.
#[test]
fn test_supported_auth_methods_for_incoming_server() {
    let config = parse(fixture!("supported_auth_methods_for_incoming_server.xml")).unwrap();
    assert_eq!(config.incoming.auth, AuthMethod::Password);
    assert_eq!(
        auths(&config.incoming_alternatives),
        [
            AuthMethod::Password,
            AuthMethod::CramMd5,
            AuthMethod::CramMd5
        ]
    );
}

// Ported from test_autoconfigXML.js test_supported_auth_methods_for_outgoing_server.
// GSSAPI and NTLM aren't supported, so those two servers are skipped.
#[test]
fn test_supported_auth_methods_for_outgoing_server() {
    let config = parse(fixture!("supported_auth_methods_for_outgoing_server.xml")).unwrap();
    assert_eq!(config.outgoing.auth, AuthMethod::None);
    assert_eq!(
        auths(&config.outgoing_alternatives),
        [
            AuthMethod::None,
            AuthMethod::None,
            AuthMethod::Password,
            AuthMethod::Password,
            AuthMethod::CramMd5,
            AuthMethod::CramMd5
        ]
    );
}

// Ported from test_autoconfigXML.js test_missing_auth_method_for_incoming_server
#[test]
fn test_missing_auth_method_for_incoming_server() {
    let error = parse(fixture!("missing_auth_method_for_incoming_server.xml")).unwrap_err();
    assert!(matches!(error, AutoconfigError::NoAuthMethod), "{error:?}");
}

// Ported from test_autoconfigXML.js test_missing_auth_method_for_outgoing_server
#[test]
fn test_missing_auth_method_for_outgoing_server() {
    let error = parse(fixture!("missing_auth_method_for_outgoing_server.xml")).unwrap_err();
    assert!(matches!(error, AutoconfigError::NoAuthMethod), "{error:?}");
}

// Ported from test_autoconfigXML.js test_skipping_unsupported_auth_methods
#[test]
fn test_skipping_unsupported_auth_methods() {
    let config = parse(fixture!("skipping_unsupported_auth_methods.xml")).unwrap();
    assert_eq!(config.incoming.auth, AuthMethod::Password);
    assert_eq!(config.outgoing.auth, AuthMethod::Password);
}

#[test]
fn a_basic_imap_file_keeps_its_placeholders_and_source() {
    let config = parse_client_config(
        fixture!("basic.imap.test.xml"),
        ConfigSource::Isp { https: true },
    )
    .unwrap();
    assert_eq!(config.source, ConfigSource::Isp { https: true });
    assert_eq!(config.domains, ["imap.test"]);
    assert_eq!(
        (config.incoming.host.as_str(), config.incoming.port),
        ("mail.imap.test", 993)
    );
    assert_eq!(config.incoming.username, "%EMAILLOCALPART%");
    assert_eq!(config.outgoing.port, 465);
    assert_eq!(config.identity, IdentityDraft::default());
}

#[test]
fn a_pop3_only_file_has_no_usable_incoming_server() {
    let error = parse(fixture!("pop.test.test.xml")).unwrap_err();
    assert!(
        matches!(&error, AutoconfigError::UnsupportedProtocol(kind) if kind == "pop3"),
        "{error:?}"
    );
}

#[test]
fn malformed_or_foreign_xml_is_rejected() {
    assert!(matches!(
        parse("<clientConfig><emailProvider"),
        Err(AutoconfigError::Xml(_))
    ));
    assert!(matches!(
        parse("<html><body>Not found</body></html>"),
        Err(AutoconfigError::NoEmailProvider)
    ));
    let no_domain = r#"<clientConfig><emailProvider id="x.test"/></clientConfig>"#;
    assert!(matches!(parse(no_domain), Err(AutoconfigError::NoDomain)));
}

#[test]
fn entities_and_placeholder_hosts_are_read() {
    let xml = r#"<?xml version="1.0"?>
<clientConfig version="1.1"><emailProvider id="x.test">
  <domain>x.test</domain><displayName>X &amp; Y</displayName>
  <incomingServer type="imap"><hostname>imap.%EMAILDOMAIN%</hostname><port>993</port>
    <socketType>SSL</socketType><authentication>password-encrypted</authentication></incomingServer>
  <outgoingServer type="smtp"><hostname>SMTP.X.TEST</hostname><port>587</port>
    <socketType>STARTTLS</socketType><authentication>plain</authentication></outgoingServer>
</emailProvider></clientConfig>"#;
    let config = parse(xml).unwrap();
    assert_eq!(config.display_name, "X & Y");
    assert_eq!(config.incoming.host, "imap.%EMAILDOMAIN%");
    assert_eq!(config.incoming.auth, AuthMethod::CramMd5);
    assert_eq!(config.outgoing.host, "smtp.x.test");
    assert_eq!(config.outgoing.username, "");
}
