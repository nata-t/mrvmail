use reqwest::header::LOCATION;
use url::{Host, Url};

use super::HttpError;
use super::client::{FetchOptions, HttpBody, HttpClient, read_body, usable_auth};
use crate::dns::registrable_domain;

/// The longest redirect chain [`HttpClient::fetch`] follows.
pub const MAX_REDIRECTS: usize = 5;

// ANCHOR: can_forward_credentials
/// Whether credentials meant for `from` may go to `to` without asking: `to`
/// must use https and belong to the same site, its registrable domain
/// (`canForwardCredentials`). The server we come from already had the
/// credentials; this stops a misconfigured or parked domain from leaking them
/// in cleartext or to someone else.
#[must_use]
pub fn can_forward_credentials(from: &Url, to: &Url) -> bool {
    to.scheme() == "https" && site(from).is_some_and(|site_from| site(to) == Some(site_from))
}
// ANCHOR_END: can_forward_credentials

/// The schemeless site (`Services.eTLD.getSchemelessSite`): the registrable
/// domain of a name, or an IP address as it is.
fn site(url: &Url) -> Option<String> {
    match url.host()? {
        Host::Domain(name) => registrable_domain(name),
        Host::Ipv4(ip) => Some(ip.to_string()),
        Host::Ipv6(ip) => Some(ip.to_string()),
    }
}

/// Fetches `start`, following redirects. Credentials go only to `start`'s
/// origin, as a browser does for an `XMLHttpRequest`.
pub(super) async fn follow(
    client: &HttpClient,
    start: &Url,
    options: &FetchOptions,
) -> Result<HttpBody, HttpError> {
    let mut current = start.clone();
    for _ in 0..=MAX_REDIRECTS {
        let with_auth = current.origin() == start.origin();
        let response = client.send(&current, options, with_auth).await?;
        match location(&current, &response) {
            Some(next) => current = next,
            None => return finish(start, current, response, options).await,
        }
    }
    Err(HttpError::TooManyRedirects { url: current })
}

/// The next URL of a redirect response, if it is one with a usable
/// `Location`.
fn location(current: &Url, response: &reqwest::Response) -> Option<Url> {
    if !response.status().is_redirection() {
        return None;
    }
    let target = response.headers().get(LOCATION)?.to_str().ok()?;
    let next = current.join(target).ok()?;
    matches!(next.scheme(), "http" | "https").then_some(next)
}

async fn finish(
    start: &Url,
    end: Url,
    response: reqwest::Response,
    options: &FetchOptions,
) -> Result<HttpBody, HttpError> {
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(HttpError::Status { status, url: end });
    }
    // An authenticated https answer that came over plain http could be from
    // anyone (Thunderbird's downgrade guard in `fetchHTTP`).
    if usable_auth(options).is_some() && start.scheme() == "https" && end.scheme() != "https" {
        return Err(HttpError::Downgraded { url: end });
    }
    read_body(end, response).await
}

// ANCHOR: retry_with_auth
/// An authenticated request was redirected and then failed, most likely
/// because the credentials stayed behind. Repeat it once at the new URL with
/// credentials if that is safe; otherwise fail, naming an https target so the
/// caller can ask the user (`retryRedirectWithAuth`).
pub(super) async fn retry_with_auth(
    client: &HttpClient,
    (from, to): (&Url, Url),
    status: u16,
    options: &FetchOptions,
) -> Result<HttpBody, HttpError> {
    if !can_forward_credentials(from, &to) {
        tracing::info!(%from, %to, "redirect target isn't trusted with the credentials");
        return Err(if to.scheme() == "https" {
            HttpError::RedirectNeedsConsent { url: to }
        } else {
            HttpError::Status { status, url: to }
        });
    }
    tracing::info!(%from, %to, "redirected and failed; retrying with credentials");
    // The query was added to the first URL only (`urlArgs: {}`).
    follow(client, &to, options).await
}
// ANCHOR_END: retry_with_auth

#[cfg(test)]
#[path = "redirect_tests.rs"]
mod tests;
