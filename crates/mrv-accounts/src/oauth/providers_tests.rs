use mrv_types::Protocol;

use super::*;

fn issuer_of(host: &str) -> Option<&'static str> {
    host_details(host, Protocol::Imap).map(|details| details.issuer.id)
}

#[test]
fn mail_hosts_match_their_parent_domain() {
    assert_eq!(issuer_of("imap.gmail.com"), Some("accounts.google.com"));
    assert_eq!(
        issuer_of("smtp.googlemail.com"),
        Some("accounts.google.com")
    );
    assert_eq!(
        issuer_of("outlook.office365.com"),
        Some("login.microsoftonline.com")
    );
    assert_eq!(
        issuer_of("smtp-mail.outlook.com"),
        Some("login.microsoftonline.com")
    );
    assert_eq!(
        issuer_of("autodiscover.hotmail.com"),
        Some("login.microsoftonline.com")
    );
}

#[test]
fn the_domain_itself_matches_and_case_and_a_root_dot_are_ignored() {
    assert_eq!(issuer_of("gmail.com"), Some("accounts.google.com"));
    assert_eq!(issuer_of("IMAP.Gmail.COM."), Some("accounts.google.com"));
}

#[test]
fn lookalike_hosts_do_not_match() {
    assert_eq!(issuer_of("notgmail.com"), None);
    assert_eq!(issuer_of("gmail.com.evil.example"), None);
    assert_eq!(issuer_of("imap.example.com"), None);
    assert_eq!(issuer_of("com"), None);
    assert_eq!(issuer_of(""), None);
}

#[test]
fn google_scopes_are_the_same_for_imap_and_smtp() {
    let imap = host_details("imap.gmail.com", Protocol::Imap).unwrap();
    let smtp = host_details("smtp.gmail.com", Protocol::Smtp).unwrap();
    assert_eq!(imap.required_scopes.to_string(), "https://mail.google.com/");
    assert_eq!(smtp.required_scopes, imap.required_scopes);
    assert_eq!(imap.all_scopes.to_string(), "https://mail.google.com/");
}

#[test]
fn microsoft_scopes_add_offline_access() {
    let imap = host_details("outlook.office365.com", Protocol::Imap).unwrap();
    assert_eq!(
        imap.required_scopes.to_string(),
        "https://outlook.office.com/IMAP.AccessAsUser.All offline_access"
    );
    let smtp = host_details("smtp.office365.com", Protocol::Smtp).unwrap();
    assert_eq!(
        smtp.required_scopes.to_string(),
        "https://outlook.office.com/SMTP.Send offline_access"
    );
    assert!(imap.all_scopes.covers(&smtp.required_scopes));
    assert!(imap.all_scopes.covers(&imap.required_scopes));
}

#[test]
fn issuers_are_found_by_id() {
    assert_eq!(issuer_by_id("accounts.google.com"), Some(&GOOGLE));
    assert_eq!(issuer_by_id("login.microsoftonline.com"), Some(&MICROSOFT));
    assert_eq!(issuer_by_id("oauth.yandex.com"), None);
}

#[test]
fn issuers_use_the_registered_redirect_and_client() {
    assert_eq!(GOOGLE.redirect_host, RedirectHost::Loopback127);
    assert_eq!(GOOGLE.client, ClientKey::Google);
    assert_eq!(MICROSOFT.redirect_host, RedirectHost::Localhost);
    assert_eq!(MICROSOFT.client, ClientKey::Microsoft);
}
