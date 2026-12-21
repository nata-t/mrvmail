use std::fmt;
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use url::Url;
use zeroize::Zeroizing;

use super::{HttpClientBuilder, HttpError, redirect};

/// Thunderbird's default (`fetchHTTP`: `args.timeout || 5000`).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

// ANCHOR: fetch_options
/// How to make one request (`fetchHTTP`'s `args`).
#[derive(Debug, Clone)]
pub struct FetchOptions {
    /// The whole request, body included, must finish within this.
    pub timeout: Duration,
    /// Sent as `Authorization: Basic …` when set.
    pub basic_auth: Option<BasicAuth>,
    pub headers: Vec<(String, String)>,
    /// Appended to the URL's query (`urlArgs`).
    pub query: Vec<(String, String)>,
}
// ANCHOR_END: fetch_options

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_TIMEOUT,
            basic_auth: None,
            headers: Vec::new(),
            query: Vec::new(),
        }
    }
}

/// A username and password for HTTP Basic authentication. The password is
/// wiped on drop and never printed.
#[derive(Clone)]
pub struct BasicAuth {
    pub username: String,
    pub password: Zeroizing<String>,
}

impl fmt::Debug for BasicAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BasicAuth({}, ***)", self.username)
    }
}

/// A successful response: where it finally came from, its type and its text.
#[derive(Debug, Clone)]
pub struct HttpBody {
    pub url: Url,
    pub content_type: Option<String>,
    pub text: String,
}

/// A shared HTTP client: rustls with the system's roots, no cookies, and
/// redirects checked before credentials follow them. Clones share one
/// connection pool.
#[derive(Debug, Clone)]
pub struct HttpClient {
    pub(super) inner: reqwest::Client,
}

impl HttpClient {
    /// A client that trusts the system's certificate roots.
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] when the TLS settings can't be built.
    pub fn new() -> Result<Self, HttpError> {
        Self::builder().build()
    }

    /// Starts a client with extra roots or fixed addresses.
    #[must_use]
    pub fn builder() -> HttpClientBuilder {
        HttpClientBuilder::default()
    }

    // ANCHOR: fetch
    /// GETs `url` and returns its text (`fetchHTTP`), following up to
    /// [`MAX_REDIRECTS`](super::MAX_REDIRECTS) redirects. Credentials go only
    /// to the requested origin; when an authenticated request fails after a
    /// redirect, it is repeated with credentials if
    /// [`can_forward_credentials`](super::can_forward_credentials) allows it.
    ///
    /// # Errors
    ///
    /// [`HttpError::Network`], [`HttpError::Timeout`], [`HttpError::Status`]
    /// for a final status outside 200–299, and the redirect errors
    /// [`HttpError::RedirectNeedsConsent`], [`HttpError::Downgraded`] and
    /// [`HttpError::TooManyRedirects`].
    pub async fn fetch(&self, url: &Url, options: &FetchOptions) -> Result<HttpBody, HttpError> {
        let mut url = url.clone();
        append_query(&mut url, &options.query);
        tracing::debug!(%url, "fetching");
        match redirect::follow(self, &url, options).await {
            Err(HttpError::Status { status, url: end })
                if usable_auth(options).is_some() && end != url =>
            {
                redirect::retry_with_auth(self, (&url, end), status, options).await
            }
            other => other,
        }
    }
    // ANCHOR_END: fetch

    /// One request, with no redirects followed; credentials only when
    /// `with_auth`.
    pub(super) async fn send(
        &self,
        url: &Url,
        options: &FetchOptions,
        with_auth: bool,
    ) -> Result<reqwest::Response, HttpError> {
        let mut request = self.inner.get(url.clone()).timeout(options.timeout);
        for (name, value) in &options.headers {
            request = request.header(name, value);
        }
        if let Some(auth) = usable_auth(options).filter(|_| with_auth) {
            request = request.basic_auth(&auth.username, Some(auth.password.as_str()));
        }
        request.send().await.map_err(|error| failed(url, error))
    }
}

/// Thunderbird only authenticates when both the username and the password
/// are set.
pub(super) fn usable_auth(options: &FetchOptions) -> Option<&BasicAuth> {
    options
        .basic_auth
        .as_ref()
        .filter(|auth| !auth.username.is_empty() && !auth.password.is_empty())
}

fn append_query(url: &mut Url, query: &[(String, String)]) {
    if query.is_empty() {
        return;
    }
    let mut pairs = url.query_pairs_mut();
    for (name, value) in query {
        pairs.append_pair(name, value);
    }
}

pub(super) async fn read_body(
    url: Url,
    response: reqwest::Response,
) -> Result<HttpBody, HttpError> {
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let text = response.text().await.map_err(|error| failed(&url, error))?;
    Ok(HttpBody {
        url,
        content_type,
        text,
    })
}

fn failed(url: &Url, source: reqwest::Error) -> HttpError {
    if source.is_timeout() {
        HttpError::Timeout { url: url.clone() }
    } else {
        HttpError::Network {
            url: url.clone(),
            source,
        }
    }
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
