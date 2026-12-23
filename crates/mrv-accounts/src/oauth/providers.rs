//! Which `OAuth2` issuer serves a mail host, and with which scopes
//! (`OAuth2Providers.sys.mjs`: `kHostnames`, `kIssuers`,
//! `getHostnameDetails`). Only Google and Microsoft; never Thunderbird's
//! client IDs (decision 0023).
use mrv_types::Protocol;

use super::{ClientKey, ScopeSet};

/// Which loopback name the redirect URI uses; it must match the registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedirectHost {
    /// `http://127.0.0.1:<port>`.
    Loopback127,
    /// `http://localhost:<port>`; the browser may resolve it to `::1`.
    Localhost,
}

// ANCHOR: issuer_details
/// One authorization server.
#[derive(Debug, PartialEq, Eq)]
pub struct IssuerDetails {
    /// The key refresh tokens are stored under (`oauth://<id>/<user>`).
    pub id: &'static str,
    pub auth_endpoint: &'static str,
    pub token_endpoint: &'static str,
    /// The RFC 9207 `iss` value the redirect must carry, if the issuer sends one.
    pub issuer_identifier: Option<&'static str>,
    pub redirect_host: RedirectHost,
    pub client: ClientKey,
    /// Scopes for IMAP and for SMTP, and scopes every request adds.
    pub imap_scopes: &'static [&'static str],
    pub smtp_scopes: &'static [&'static str],
    pub extra_scopes: &'static [&'static str],
}
// ANCHOR_END: issuer_details

pub static GOOGLE: IssuerDetails = IssuerDetails {
    id: "accounts.google.com",
    auth_endpoint: "https://accounts.google.com/o/oauth2/auth",
    token_endpoint: "https://www.googleapis.com/oauth2/v3/token",
    issuer_identifier: Some("https://accounts.google.com"),
    redirect_host: RedirectHost::Loopback127,
    client: ClientKey::Google,
    imap_scopes: &["https://mail.google.com/"],
    smtp_scopes: &["https://mail.google.com/"],
    extra_scopes: &[],
};

pub static MICROSOFT: IssuerDetails = IssuerDetails {
    id: "login.microsoftonline.com",
    auth_endpoint: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
    token_endpoint: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
    issuer_identifier: None,
    redirect_host: RedirectHost::Localhost,
    client: ClientKey::Microsoft,
    imap_scopes: &["https://outlook.office.com/IMAP.AccessAsUser.All"],
    smtp_scopes: &["https://outlook.office.com/SMTP.Send"],
    // Asks Microsoft for a refresh token.
    extra_scopes: &["offline_access"],
};

/// Hostnames, and parents of hostnames, with a built-in issuer (`kHostnames`).
const HOSTNAMES: &[(&str, &IssuerDetails)] = &[
    ("gmail.com", &GOOGLE),
    ("googlemail.com", &GOOGLE),
    ("office365.com", &MICROSOFT),
    ("outlook.com", &MICROSOFT),
    ("hotmail.com", &MICROSOFT),
];

/// The issuer for a host and the scopes to ask for.
#[derive(Debug, PartialEq, Eq)]
pub struct HostOAuth {
    pub issuer: &'static IssuerDetails,
    /// What this protocol needs; a stored grant must cover it.
    pub required_scopes: ScopeSet,
    /// Every mail scope the issuer knows, asked for at sign-in so one consent
    /// covers IMAP and SMTP.
    pub all_scopes: ScopeSet,
}

impl IssuerDetails {
    /// The scopes `protocol` needs, extra scopes included.
    #[must_use]
    pub fn required_scopes(&self, protocol: Protocol) -> ScopeSet {
        let scopes = match protocol {
            Protocol::Imap => self.imap_scopes,
            Protocol::Smtp => self.smtp_scopes,
        };
        ScopeSet::from_list(scopes).union(&ScopeSet::from_list(self.extra_scopes))
    }

    /// IMAP, SMTP and extra scopes together.
    #[must_use]
    pub fn all_scopes(&self) -> ScopeSet {
        self.required_scopes(Protocol::Imap)
            .union(&self.required_scopes(Protocol::Smtp))
    }
}

// ANCHOR: host_details
/// The issuer for `host`: the host itself, then each parent domain, so
/// `imap.gmail.com` matches `gmail.com` (`_getBuiltInDetails`).
#[must_use]
pub fn host_details(host: &str, protocol: Protocol) -> Option<HostOAuth> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let mut candidate = host.as_str();
    loop {
        if let Some((_, issuer)) = HOSTNAMES.iter().find(|(name, _)| *name == candidate) {
            return Some(HostOAuth {
                issuer,
                required_scopes: issuer.required_scopes(protocol),
                all_scopes: issuer.all_scopes(),
            });
        }
        candidate = candidate.split_once('.')?.1;
    }
}
// ANCHOR_END: host_details

/// The built-in issuer with this ID (`getIssuerDetails`).
#[must_use]
pub fn issuer_by_id(id: &str) -> Option<&'static IssuerDetails> {
    [&GOOGLE, &MICROSOFT]
        .into_iter()
        .find(|issuer| issuer.id == id)
}

#[cfg(test)]
#[path = "providers_tests.rs"]
mod tests;
