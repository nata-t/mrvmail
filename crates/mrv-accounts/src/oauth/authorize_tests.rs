use super::*;
use crate::oauth::{GOOGLE, MICROSOFT};

fn query(url: &Url) -> Vec<(String, String)> {
    url.query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

fn google_check() -> RedirectCheck<'static> {
    RedirectCheck {
        expected_state: "s1",
        issuer_identifier: GOOGLE.issuer_identifier,
        auth_endpoint: GOOGLE.auth_endpoint,
    }
}

fn microsoft_check() -> RedirectCheck<'static> {
    RedirectCheck {
        expected_state: "s1",
        issuer_identifier: MICROSOFT.issuer_identifier,
        auth_endpoint: MICROSOFT.auth_endpoint,
    }
}

fn redirect(query: &str) -> Url {
    Url::parse(&format!("http://127.0.0.1:5000/?{query}")).unwrap()
}

#[test]
fn the_url_carries_every_parameter() {
    let scope = ScopeSet::parse("b a");
    let url = authorization_url(&AuthRequest {
        auth_endpoint: GOOGLE.auth_endpoint,
        client_id: "id.apps",
        scope: &scope,
        state: "s1",
        challenge: "ch",
        redirect_uri: "http://127.0.0.1:5000",
        login_hint: Some("me@gmail.com"),
    })
    .unwrap();
    assert_eq!(url.host_str(), Some("accounts.google.com"));
    assert_eq!(url.path(), "/o/oauth2/auth");
    let pairs = query(&url);
    let expected = [
        ("response_type", "code"),
        ("client_id", "id.apps"),
        ("scope", "a b"),
        ("state", "s1"),
        ("code_challenge_method", "S256"),
        ("code_challenge", "ch"),
        ("redirect_uri", "http://127.0.0.1:5000"),
        ("login_hint", "me@gmail.com"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    assert_eq!(pairs, expected);
    // Spaces in the scope are encoded, not left raw.
    assert!(url.as_str().contains("scope=a+b"));
}

#[test]
fn an_empty_scope_and_no_hint_are_left_out() {
    let scope = ScopeSet::default();
    let url = authorization_url(&AuthRequest {
        auth_endpoint: MICROSOFT.auth_endpoint,
        client_id: "c",
        scope: &scope,
        state: "s",
        challenge: "x",
        redirect_uri: "http://localhost:1",
        login_hint: None,
    })
    .unwrap();
    let names: Vec<String> = query(&url).into_iter().map(|(k, _)| k).collect();
    assert!(!names.contains(&"scope".to_owned()));
    assert!(!names.contains(&"login_hint".to_owned()));
}

#[test]
fn a_matching_redirect_gives_the_code() {
    let url = redirect("code=4%2F0abc&state=s1&iss=https%3A%2F%2Faccounts.google.com");
    let code = parse_redirect(&url, google_check()).unwrap();
    assert_eq!(code.0.expose(), "4/0abc");
}

// Ported from test_oAuth2Module.js testExternalRequestRejectsMismatchedState.
#[test]
fn a_different_or_missing_state_is_rejected() {
    let other = redirect("code=c&state=s2&iss=https%3A%2F%2Faccounts.google.com");
    assert!(matches!(
        parse_redirect(&other, google_check()),
        Err(OAuthError::StateMismatch)
    ));
    let missing = redirect("code=c&iss=https%3A%2F%2Faccounts.google.com");
    assert!(matches!(
        parse_redirect(&missing, google_check()),
        Err(OAuthError::StateMismatch)
    ));
}

#[test]
fn google_requires_its_issuer() {
    let missing = redirect("code=c&state=s1");
    assert!(matches!(
        parse_redirect(&missing, google_check()),
        Err(OAuthError::WrongIssuer)
    ));
    let other = redirect("code=c&state=s1&iss=https%3A%2F%2Fevil.example");
    assert!(matches!(
        parse_redirect(&other, google_check()),
        Err(OAuthError::WrongIssuer)
    ));
}

#[test]
fn an_undeclared_issuer_must_share_the_endpoint_origin() {
    let none = redirect("code=c&state=s1");
    assert!(parse_redirect(&none, microsoft_check()).is_ok());
    let same = redirect("code=c&state=s1&iss=https%3A%2F%2Flogin.microsoftonline.com%2Ftid%2Fv2.0");
    assert!(parse_redirect(&same, microsoft_check()).is_ok());
    let other = redirect("code=c&state=s1&iss=https%3A%2F%2Faccounts.google.com");
    assert!(matches!(
        parse_redirect(&other, microsoft_check()),
        Err(OAuthError::WrongIssuer)
    ));
}

#[test]
fn access_denied_is_denied() {
    let url = redirect("error=access_denied&state=s1");
    assert!(matches!(
        parse_redirect(&url, microsoft_check()),
        Err(OAuthError::Denied)
    ));
}

#[test]
fn other_errors_keep_the_server_text() {
    let url = redirect("error=invalid_scope&error_description=Bad+scope&state=s1");
    let err = parse_redirect(&url, microsoft_check()).unwrap_err();
    assert!(
        matches!(&err, OAuthError::Server { error, description }
            if error == "invalid_scope" && description.as_deref() == Some("Bad scope")),
        "{err:?}"
    );
    let no_code = redirect("state=s1");
    assert!(matches!(
        parse_redirect(&no_code, microsoft_check()),
        Err(OAuthError::Server { error, .. }) if error == "no_code"
    ));
}

#[test]
fn the_code_never_prints() {
    let url = redirect("code=secret-code&state=s1");
    let code = parse_redirect(&url, microsoft_check()).unwrap();
    assert!(!format!("{code:?}").contains("secret-code"));
}
